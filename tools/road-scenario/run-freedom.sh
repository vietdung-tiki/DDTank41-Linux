#!/bin/bash
# run-freedom.sh <dotnet|rust> <label>: a Freedom (room type 1) game that Road runs itself (GameMgr),
# two AIR clients: rstestc1 (UserID 1) creates the room, rstestc2 (UserID 3) quick-joins it, both
# get ready, the host starts. The clients load the map by themselves; after WAIT seconds of play
# rstestc2 leaves the room (m_game.RemovePlayer), so rstestc1's team wins.
S=/private/tmp/claude-501/s/034750785961/scratchpad; Q=$S/q5; A=$S/p4; R=/Users/lap-01124/Documents/GIT/VD/DDTank41-Linux
OUT=$A/$2.jsonl; rm -f $OUT $OUT.inject
pkill -f "road-proxy 127.0.0.1:16202" 2>/dev/null; pkill -9 -f "adl -profile" 2>/dev/null
docker rm -f ddtrs-game-1 >/dev/null 2>&1
$S/q.sh project_player34 < $Q/snap-player.sql || exit 1
$Q/game.sh $1 ${IMG:-ddtank-game:rs-c6} || exit 1
docker stop ddtrs-fwd-road >/dev/null 2>&1
$R/rust/target/debug/road-proxy 127.0.0.1:16202 127.0.0.1:16402 $OUT $R/Road.Service/App.config > $A/$2.proxy.log 2>&1 &
sleep 1
cd ~/Documents/GIT/VD/ddtank-android/air; AIR_SDK=$(cd ../../patch-tools/airsdk && pwd)
"$AIR_SDK/bin/adl" -profile mobileDevice -screensize 720x1280:720x1280 build/app.xml build -- http://127.0.0.1:16400 rstestc1 "$(cat $S/center/stack/rstestc.pw)" 3600 > $A/adl1.log 2>&1 &
for i in $(seq 1 120); do grep -q '"dir":"s2c","code":1,' $OUT 2>/dev/null && break; sleep 1; done
"$AIR_SDK/bin/adl" -profile mobileDevice -screensize 720x1280:720x1280 $A/app2.xml build -- http://127.0.0.1:16400 rstestc2 "$(cat $S/center/stack/rstestc.pw)" 3600 > $A/adl2.log 2>&1 &
for i in $(seq 1 120); do [ "$(grep -c '"dir":"s2c","code":1,' $OUT)" -ge 2 ] && break; sleep 1; done
[ "$(grep -c '"dir":"s2c","code":1,' $OUT)" -ge 2 ] || { echo "no login"; exit 1; }
sleep 25
inj(){ echo "$1" >> $OUT.inject; sleep ${2:-2}; }
h(){ printf '%08x' $(( $1 & 0xffffffff )); }
b(){ printf '%02x' $1; }
str(){ printf '%04x' ${#1}; printf '%s' "$1" | xxd -p | tr -d '\n'; }
inj "@rstestc1 94 $(h 0)$(b 1)$(b 2)$(str t1)$(str '')"   # create a Freedom room, time type 2
inj "@rstestc2 94 $(h 1)00$(h 1)$(h 0)"                    # quick-join a Freedom room
inj "@rstestc2 94 $(h 15)$(b 1)"                           # ready
inj "@rstestc1 94 $(h 7)" ${WAIT:-60}                      # start: StartPVPGame, the clients load and play
inj "@rstestc2 94 $(h 5)" 35                               # rstestc2 leaves: RemovePlayer -> game over; wait past
# the 20 s GameOver WaitTime (quitting before Stop costs a living player Grade*12 GP, see CSHARP_BUGS_TODO)
pkill -9 -f "adl -profile"; sleep 8
pkill -f "road-proxy 127.0.0.1:16202"
$S/q.sh -B project_player34 -e "select UserID,Grade,GP,Gold,Money,GiftToken,Offer,Win,Total,Escape,FightPower from sys_users_detail where UserID in (1,3) order by UserID; select UserID,BagType,Place,TemplateID,Count,IsExist from sys_users_goods where UserID in (1,3) and BagType in (4,5,6) order by UserID,BagType,Place;" > $A/$2.db.txt 2>&1
echo done $2; grep -c . $OUT
