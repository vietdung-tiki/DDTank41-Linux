#!/bin/bash
# game.sh <dotnet|rust> <image>: recreate ddtrs-game-1 (config from q5/game-inspect.json) with that Road impl.
# DDT_ROAD_SEED=1 for repeatable randoms (C# Det seed is the same env? see start.sh).
set -e
S=/private/tmp/claude-501/s/034750785961/scratchpad
umask 077
python3 - "$1" > $S/q5/game.env <<'PY'
import json,sys
c=json.load(open('/private/tmp/claude-501/s/034750785961/scratchpad/q5/game-inspect.json'))[0]
for e in c['Config']['Env']:
    k=e.split('=',1)[0]
    if k in ('DDTANK_ROAD_IMPL','DDT_ROAD_SEED'): continue
    print(e)
print('DDTANK_ROAD_IMPL='+sys.argv[1]); print('DDT_ROAD_SEED=12345')
PY
docker rm -f ddtrs-game-1 >/dev/null 2>&1 || true
docker run -d --name ddtrs-game-1 --network ddtrs_default --network-alias game \
  -p 127.0.0.1:16400:16200 -p 127.0.0.1:16401:16201 -p 127.0.0.1:16402:16202 \
  -v /Users/lap-01124/Documents/GIT/VD/DDTank41-Linux/deploy/docker/data/resource-cache:/data/resource-cache \
  -v $S/center/stack/data/logs:/var/log/ddtank \
  --env-file $S/q5/game.env "$2" >/dev/null
for i in $(seq 1 240); do
  if docker logs ddtrs-game-1 2>&1 | grep -q "All services are running"; then echo "up ($1)"; exit 0; fi
  if ! docker ps -q -f name=ddtrs-game-1 | grep -q .; then echo "container died"; docker logs ddtrs-game-1 2>&1 | tail -20; exit 1; fi
  sleep 1
done
echo timeout; exit 1
