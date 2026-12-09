#!/usr/bin/env bash
# Entrypoint of the DDTank game image (deploy/docker/Dockerfile).
# 1. writes /app/<Service>/appSettings.local.config from the environment (App.config merges it);
# 2. starts Center -> Fighting -> Road -> Tank.Web -> GameAdmin.Web, each after the previous one is ready;
# 3. if one of them exits, stops the others and exits, so Docker restarts the container.
# Environment (see deploy/docker/.env.example):
#   DDTANK_PUBLIC_URL (required)   address players open, e.g. http://203.0.113.5:16200
#   DDTANK_DB_PASSWORD (required)  password of the MariaDB login "ddtank"
#   DDTANK_ADMIN_PASSWORD          GameAdmin.Web login; empty = the admin site refuses every login
#   DDTANK_DB_HOST, DDTANK_DB_PORT (default mariadb, 16207)
# Ports inside the container (all 162xx): 16200 Tank.Web, 16201 GameAdmin.Web, 16202 game server,
# 16203 center, 16204 fighting, 16205/16206 center WCF (net.tcp/http).
#   DDTANK_RUFFLE_URL, DDTANK_RESOURCE_UPSTREAM
#   DDTANK_WEB_IMPL, DDTANK_CENTER_IMPL, DDTANK_FIGHT_IMPL, DDTANK_ROAD_IMPL, DDTANK_ADMIN_IMPL  "rust" runs
#                                  the Rust port of Tank.Web / Center / Fighting.Service / Road.Service
#                                  (phase 1: login + hall only) / GameAdmin.Web (default dotnet)
#   DDTANK_SOCKET_HOST             game server address given to clients (default 127.0.0.1); set it to the
#                                  public IP so native clients (the AIR app) can connect to 16202
set -euo pipefail

if [ "$(id -u)" = 0 ]; then
  chown -R app:app /data /var/log/ddtank
  HOME=/home/app exec setpriv --reuid=app --regid=app --init-groups "$0" "$@"
fi

: "${DDTANK_PUBLIC_URL:?set DDTANK_PUBLIC_URL, e.g. http://<server ip>:16200}"
: "${DDTANK_DB_PASSWORD:?set DDTANK_DB_PASSWORD}"
PUBLIC="${DDTANK_PUBLIC_URL%/}"
HOST="${DDTANK_DB_HOST:-mariadb}"
DBPORT="${DDTANK_DB_PORT:-16207}"
WEB=16200; ADMIN=16201; GAME=16202; CENTER=16203; FIGHT=16204; CENTER_TCP=16205; CENTER_HTTP=16206
# The Rust Center serves only the SOAP/HTTP endpoint; the .NET clients pick the binding from the scheme.
if [ "${DDTANK_CENTER_IMPL:-dotnet}" = rust ]; then
  CENTER_ADDRESS="http://127.0.0.1:$CENTER_HTTP/CenterService/"
else
  CENTER_ADDRESS="net.tcp://127.0.0.1:$CENTER_TCP/"
fi
SITE=/srv/ddtank
LOGS=/var/log/ddtank

xml() { printf '%s' "$1" | sed 's/&/\&amp;/g; s/"/\&quot;/g; s/</\&lt;/g'; }
add() { printf '\t<add key="%s" value="%s" />\n' "$1" "$(xml "$2")"; }
cs() { printf 'Server=%s;Port=%s;Database=%s;User ID=ddtank;Password="%s";Pooling=true;ConvertZeroDateTime=true' "$HOST" "$DBPORT" "$1" "$DDTANK_DB_PASSWORD"; }

settings() {
  add conString "$(cs Project_Player34)"
  add crosszoneString "$(cs Project_Game34)"
  add membershipDb "$(cs Db_Membership)"
  case "$1" in
    Center.Service)
      add Port $CENTER
      add CenterServiceTcpPort $CENTER_TCP
      add CenterServiceHttpPort $CENTER_HTTP
      ;;
    Fighting.Service)
      add Port $FIGHT
      ;;
    Road.Service)
      add Port $GAME
      # All interfaces of the container: only reachable through the published port (DDTANK_GAME_BIND,
      # default 127.0.0.1 of the host), used by native clients (the AIR app) instead of the WebSocket proxy.
      add IP 0.0.0.0
      add LoginServerPort $CENTER
      add CenterServiceAddress "$CENTER_ADDRESS"
      # The Rust Road calls Center over its SOAP/HTTP endpoint (same contract as net.tcp).
      add CenterServiceHttpAddress "http://127.0.0.1:$CENTER_HTTP/CenterService/"
      ;;
    Tank.Web)
      add Web.Urls "http://0.0.0.0:$WEB"
      add Web.SocketPorts $GAME
      # Host the client is told to open (Server_List.IP); the proxy still connects to 127.0.0.1.
      [ -n "${DDTANK_SOCKET_HOST:-}" ] && add Web.SocketHost "$DDTANK_SOCKET_HOST"
      add CenterServiceAddress "$CENTER_ADDRESS"
      # The Rust Tank.Web calls Center over its SOAP/HTTP endpoint (same contract as net.tcp).
      add CenterServiceHttpAddress "http://127.0.0.1:$CENTER_HTTP/CenterService/"
      add Web.PublicBaseUrl "$PUBLIC"
      add Web.RequestRoot "$SITE/Tank.Request"
      add Web.SiteRoot "$SITE/Tank.Flash"
      add Web.FlashRoot "$SITE/flash"
      add Web.ResourceRoot /data/resource
      add Web.ResourceCacheRoot /data/resource-cache
      [ -n "${DDTANK_RUFFLE_URL:-}" ] && add Web.RuffleUrl "$DDTANK_RUFFLE_URL"
      [ -n "${DDTANK_RESOURCE_UPSTREAM:-}" ] && add Web.ResourceUpstream "$DDTANK_RESOURCE_UPSTREAM"
      add LoginUrl "$PUBLIC/Request/CreateLogin.aspx"
      add LoginOnUrl "$PUBLIC/index.htm?open=self"
      add FlashUrl "$PUBLIC/playgame.aspx"
      add FlashConfig "$PUBLIC/flash/config.xml"
      add FlashSite "$PUBLIC/flash/"
      ;;
    GameAdmin.Web)
      add Admin.Urls "http://0.0.0.0:$ADMIN"
      add CenterServiceAddress "$CENTER_ADDRESS"
      # The Rust GameAdmin.Web calls Center over its SOAP/HTTP endpoint (same contract as net.tcp).
      add CenterServiceHttpAddress "http://127.0.0.1:$CENTER_HTTP/CenterService/"
      add Admin.Root "$SITE/GameAdmin"
      add Admin.Password "${DDTANK_ADMIN_PASSWORD:-}"
      add Resource "$PUBLIC/resource/"
      # LanguageMgr appends this to the program folder (/app/GameAdmin.Web/).
      add LanguagePath "../../srv/ddtank/Tank.Request/bin/Languages/Language-vn.txt"
      ;;
  esac
}

for svc in Center.Service Fighting.Service Road.Service Tank.Web GameAdmin.Web; do
  umask 077
  { echo '<?xml version="1.0" encoding="utf-8"?>'; echo '<appSettings>'; settings "$svc"; echo '</appSettings>'; } \
    > "/app/$svc/appSettings.local.config"
done
umask 022

# Road.Service finds Fighting.Service only through battle.xml (BattleMgr.Setup), not appSettings.
cat > "/app/Road.Service/battle.xml" <<EOF
<?xml version="1.0" encoding="utf-8" ?>
<list>
	<server id="4" ip="127.0.0.1" port="$FIGHT" key="1,7road" />
</list>
EOF

pids=()
stop_all() {
  trap - TERM INT
  echo "Stopping..."
  for ((i=${#pids[@]}-1; i>=0; i--)); do kill -TERM "${pids[i]}" 2>/dev/null || true; done
  wait 2>/dev/null || true
  echo "Stopped."
}
trap 'stop_all; exit 0' TERM INT

start() { # name, folder, ready pattern [, command (default: dotnet <folder>.dll)]
  local name=$1 dir="/app/$2" ready=$3 log="$LOGS/$1.log"
  shift 3
  [ $# -gt 0 ] || set -- dotnet "$(basename "$dir").dll"
  : > "$log"
  (cd "$dir" && exec "$@" < /dev/null >> "$log" 2>&1) &
  pids+=($!)
  echo "starting $name"
  for _ in $(seq 1 300); do
    if grep -qE "$ready" "$log"; then echo "$name ready"; return; fi
    if ! kill -0 "${pids[-1]}" 2>/dev/null; then echo "$name FAILED:"; tail -30 "$log"; stop_all; exit 1; fi
    sleep 1
  done
  echo "$name did not start in 5 minutes:"; tail -30 "$log"; stop_all; exit 1
}

if [ "${DDTANK_CENTER_IMPL:-dotnet}" = rust ]; then
  # Same settings files as the .NET Center; Languages/ and macrodrop/ resolve against /app/Center.Service.
  start center Center.Service   "GameServer is now open for connections" /app/ddtank-rs/center Center.Service.dll.config appSettings.local.config
else
  start center Center.Service   "GameServer is now open for connections"
fi
if [ "${DDTANK_FIGHT_IMPL:-dotnet}" = rust ]; then
  # Same settings files as the .NET Fighting.Service; map/, bomb/ and Languages/ resolve against its folder.
  start fighting Fighting.Service "GameServer is now open for connections" /app/ddtank-rs/fighting Fighting.Service.dll.config appSettings.local.config
else
  start fighting Fighting.Service "GameServer is now open for connections"
fi
if [ "${DDTANK_ROAD_IMPL:-dotnet}" = rust ]; then
  # Same settings files as the .NET Road.Service; battle.xml and Languages/ resolve against its folder.
  start road   Road.Service     "GameServer is now open for connections" /app/ddtank-rs/road Road.Service.dll.config appSettings.local.config
else
  start road   Road.Service     "GameServer is now open for connections"
fi
if [ "${DDTANK_WEB_IMPL:-dotnet}" = rust ]; then
  # Same settings files as the .NET Tank.Web; relative paths resolve against /app/Tank.Web.
  start web    Tank.Web         "Tank.Web listening" /app/ddtank-rs/tank-web Tank.Web.dll.config appSettings.local.config
else
  start web    Tank.Web         "Tank.Web listening"
fi
if [ "${DDTANK_ADMIN_IMPL:-dotnet}" = rust ]; then
  # Same settings files as the .NET GameAdmin.Web; LanguagePath resolves against /app/GameAdmin.Web.
  start admin  GameAdmin.Web    "GameAdmin listening" /app/ddtank-rs/game-admin GameAdmin.Web.dll.config appSettings.local.config
else
  start admin  GameAdmin.Web    "GameAdmin listening"
fi
echo "All services are running: $PUBLIC/index.htm (logs in $LOGS)"

# Show the logs in "docker compose logs", and stop everything when one server exits.
tail -n 0 -F "$LOGS"/*.log &
wait -n "${pids[@]}" || true
echo "A server exited:"; tail -30 "$LOGS"/*.log
stop_all
exit 1
