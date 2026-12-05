#!/usr/bin/env bash
# Start/stop the DDTank server on macOS (Docker in colima).
#   ./ddtank.sh start     start colima + the containers, wait until the game is ready
#   ./ddtank.sh stop      stop the containers (players are saved), then colima
#   ./ddtank.sh restart
#   ./ddtank.sh rebuild   rebuild the game image after a code change, then start
#   ./ddtank.sh status
#   ./ddtank.sh logs      follow the game log (Ctrl+C to quit)
set -euo pipefail
ROOT="$(cd "$(dirname "$0")" && pwd)"
COMPOSE_DIR="$ROOT/deploy/docker"
URL="http://127.0.0.1:16200/index.htm"

compose() { (cd "$COMPOSE_DIR" && docker compose "$@"); }

colima_up() {
  if ! colima status >/dev/null 2>&1; then
    echo "Starting colima..."
    # The whole stack idles at ~1% CPU and ~850 MB RAM; 2 CPU / 3 GB is plenty.
    colima start --cpu "${COLIMA_CPU:-2}" --memory "${COLIMA_MEMORY:-3}" --disk 30
  fi
}

# Tank.Request has file pairs differing only in case (MapServerList.xml / mapserverlist.xml...).
# macOS keeps only one of each, so the image gets the wrong one: write both from git into the container.
fix_case_files() {
  local f
  for f in $(git -C "$ROOT" ls-files Tank.Request | sort -f | uniq -di); do
    git -C "$ROOT" ls-files Tank.Request | grep -ix "$f"
  done | while read -r path; do
    git -C "$ROOT" show "HEAD:$path" |
      docker exec -i -u app ddtank-game-1 sh -c "cat > '/srv/ddtank/$path'"
  done
}

wait_ready() {
  echo -n "Waiting for the game server"
  for _ in $(seq 1 60); do
    if compose logs --since 5m game 2>/dev/null | grep -q "All services are running"; then
      echo " ready"
      return 0
    fi
    echo -n "."
    sleep 5
  done
  echo " timed out: check ./ddtank.sh logs"
  return 1
}

start() {
  colima_up
  compose up -d "$@"
  wait_ready
  fix_case_files
  echo "Game:  $URL"
  echo "Admin: http://127.0.0.1:16201 (password: DDTANK_ADMIN_PASSWORD in deploy/docker/.env)"
}

stop() {
  if colima status >/dev/null 2>&1; then
    echo "Stopping containers (saving players, up to 60s)..."
    compose stop
    colima stop
  fi
  echo "Stopped."
}

case "${1:-}" in
  start) start ;;
  stop) stop ;;
  restart) stop; start ;;
  rebuild) start --build ;;
  status) colima status 2>&1 | tail -1; colima status >/dev/null 2>&1 && compose ps ;;
  logs) compose logs -f --tail 50 game ;;
  *) sed -n '2,8p' "$0" | sed 's/^# \{0,1\}//'; exit 1 ;;
esac
