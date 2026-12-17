#!/bin/bash
# run-fightlab.sh <dotnet|rust> <label>: a FightLab (room type 5) PvE game that Road runs itself
# (GameMgr.StartPVEGame): PveInfo 1001 "Cách đánh góc 20", hard level HARD (default 0 = Easy:
# mission 102 FLSS102, NPC 4 NullAi). One AIR client, rstestc1 (UserID 1): create the room,
# SetupChange to map 1001, start, then the injected 82 + loading (see below); after WAIT seconds the
# player leaves the room.
S=/private/tmp/claude-501/s/034750785961/scratchpad; Q=$S/q5; A=$S/p4; R=/Users/lap-01124/Documents/GIT/VD/DDTank41-Linux
OUT=$A/$2.jsonl; rm -f $OUT $OUT.inject
pkill -f "road-proxy 127.0.0.1:16202" 2>/dev/null; pkill -9 -f "adl -profile" 2>/dev/null
docker rm -f ddtrs-game-1 >/dev/null 2>&1
$S/q.sh project_player34 < $Q/snap-player.sql || exit 1
$Q/game.sh $1 ${IMG:-ddtank-game:rs-c7} || exit 1
docker stop ddtrs-fwd-road >/dev/null 2>&1
$R/rust/target/debug/road-proxy 127.0.0.1:16202 127.0.0.1:16402 $OUT $R/Road.Service/App.config > $A/$2.proxy.log 2>&1 &
sleep 1
BG=$R/tools/road-scenario/bg-adl.sh   # the client runs off-screen and gives the focus back
$BG vd.ddtank.air rstestc1 $S/center/stack/rstestc.pw $A/adl1.log >/dev/null
for i in $(seq 1 120); do grep -q '"dir":"s2c","code":1,' $OUT 2>/dev/null && break; sleep 1; done
grep -q '"dir":"s2c","code":1,' $OUT || { echo "no login"; exit 1; }
sleep 25
inj(){ echo "$1" >> $OUT.inject; sleep ${2:-2}; }
h(){ printf '%08x' $(( $1 & 0xffffffff )); }
b(){ printf '%02x' $1; }
str(){ printf '%04x' ${#1}; printf '%s' "$1" | xxd -p | tr -d '\n'; }
inj "@rstestc1 94 $(h 0)$(b 5)$(b 2)$(str t1)$(str '')"    # create a FightLab room
# SetupChange: mapId, roomType, isOpenBoss, password, roomname, timeMode, hardLevel, levelLimits, isCrosszone
inj "@rstestc1 94 $(h 2)$(h 1001)$(b 5)00$(str '')$(str t1)$(b 2)$(b ${HARD:-0})$(h 0)00"
inj "@rstestc1 94 $(h 7)" 8                                 # start: StartPVEGame (Prepare)
# The AIR client does not enter a FightLab game from an injected room (it needs its FightLib scene), so
# the scenario sends what that scene would: 82 (mission start), then loading 100 %. The player never
# shoots: the turns run out (FLSS102 TotalTurn 12).
inj "@rstestc1 82 01" 8                                     # GameUserStartHandler: StartGameMission
inj "@rstestc1 91 $(b 16)$(h 100)" ${WAIT:-300}             # LOADING 100
inj "@rstestc1 94 $(h 5)" 30                                # leave the room
pkill -9 -f "adl -profile"; sleep 8
pkill -f "road-proxy 127.0.0.1:16202"
$S/q.sh -B project_player34 -e "select UserID,Grade,GP,Gold,Money,GiftToken,Offer,Win,Total,Escape,FightPower,FightLabPermission from sys_users_detail where UserID=1; select UserID,BagType,Place,TemplateID,Count,IsExist from sys_users_goods where UserID=1 and BagType in (4,5,6) order by BagType,Place;" > $A/$2.db.txt 2>&1
echo done $2; grep -c . $OUT
