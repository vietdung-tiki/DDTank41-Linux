#!/bin/bash
# run-worldboss.sh <dotnet|rust> <label>: the world boss room (WORLDBOSS_CMD 102 sub-types 32-38),
# rstestc2 (UserID 3) with 5000 money. The world boss never opens (its scan timers are commented out
# in C#), so only the room part runs.
S=/private/tmp/claude-501/s/034750785961/scratchpad; Q=$S/q5; A=$S/c6; R=/Users/lap-01124/Documents/GIT/VD/DDTank41-Linux
OUT=$A/$2.jsonl; rm -f $OUT $OUT.inject
pkill -f "road-proxy 127.0.0.1:16202" 2>/dev/null; kill $(cat $S/adl.pid 2>/dev/null) 2>/dev/null; pkill -9 -f "adl -profile" 2>/dev/null
docker rm -f ddtrs-game-1 >/dev/null 2>&1
$S/q.sh project_player34 < $Q/snap-player.sql || exit 1
$S/q.sh project_player34 -e "update sys_users_detail set Money=5000, MoneyLock=0, Grade=30, GP=3490849 where UserID=3;
delete from user_buff where UserID=3 and Type between 400 and 406;" || exit 1
$Q/game.sh $1 ${IMG:-ddtank-game:rs-c6} || exit 1
docker stop ddtrs-fwd-road >/dev/null 2>&1
$R/rust/target/debug/road-proxy 127.0.0.1:16202 127.0.0.1:16402 $OUT $R/Road.Service/App.config > $A/$2.proxy.log 2>&1 &
sleep 1
cd ~/Documents/GIT/VD/ddtank-android/air; AIR_SDK=$(cd ../../patch-tools/airsdk && pwd)
( "$AIR_SDK/bin/adl" -profile mobileDevice -screensize 1200x800:1200x800 build/app.xml build -- http://127.0.0.1:16400 rstestc2 "$(cat $S/center/stack/rstestc.pw)" 3600 > $S/adl.log 2>&1 & echo $! > $S/adl.pid )
for i in $(seq 1 120); do grep -q '"dir":"s2c","code":1,' $OUT 2>/dev/null && break; sleep 1; done
grep -q '"dir":"s2c","code":1,' $OUT || { echo "no login"; exit 1; }
sleep 25
inj(){ echo "$1 $2" >> $OUT.inject; sleep ${3:-2}; }
h(){ printf '%08x' $(( $1 & 0xffffffff )); }
b(){ printf '%02x' $1; }
str(){ printf '%04x' ${#1}; printf '%s' "$1" | xxd -p | tr -d '\n'; }
inj 102 "$(b 32)"                          # ENTER_WORLDBOSSROOM: CANENTER
inj 102 "$(b 34)$(h 500)$(h 600)"          # ADDPLAYERS: private info to Center, RANKING, ENTER
inj 102 "$(b 35)$(h 510)$(h 610)$(str 1,2)" # MOVE
inj 102 "$(b 36)$(b 1)"                    # STAUTS 1
inj 102 "$(b 36)$(b 3)"                    # STAUTS 3 without a room: NRE after the update packet
inj 102 "$(b 36)$(b 3)"                    # again (States was not set)
inj 102 "$(b 37)$(h 1)00"                  # REQUEST_REVIVE: 1000 money
inj 102 "$(b 37)$(h 2)01"                  # REQUEST_REVIVE fight again: 1200
inj 102 "$(b 38)"                          # BUFF_BUY: 30 taken twice, buffer 403
inj 102 "$(b 38)"                          # BUFF_BUY again: ValidDate replaced, Value 400 / ValidCount 2 saved
inj 102 "$(b 34)$(h 520)$(h 620)"          # ADDPLAYERS again: only RANKING
inj 102 "$(b 33)"                          # LEAVE_ROOM: EXIT + SceneRemovePlayer
inj 102 "$(b 33)"                          # LEAVE_ROOM again: EXIT only
inj 102 "$(b 38)"                          # BUFF_BUY after ClearFightBuffOneMatch: no stacking
inj 102 "$(b 99)"                          # unknown sub-type
inj 102 "$(b 35)$(h 1)"                    # MOVE with a short packet
inj 102 "$(b 37)$(h 2)01"                  # REQUEST_REVIVE fight again (1420 left): 1200
inj 102 "$(b 37)$(h 2)01"                  # 220 left: not enough money
kill $(cat $S/adl.pid); pkill -9 -f "adl -profile"; sleep 8
pkill -f "road-proxy 127.0.0.1:16202"
$S/q.sh -B project_player34 -e "select Money,MoneyLock from sys_users_detail where UserID=3; select Type,ValidDate,Value,ValidCount,TemplateID,IsExist,Data from user_buff where UserID=3 order by Type;" > $A/$2.db.txt 2>&1
echo done $2; grep -c . $OUT
