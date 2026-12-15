#!/bin/bash
# run.sh <dotnet|rust> <label>: quest scenario from the q5 snapshot, recorded through road-proxy.
S=/private/tmp/claude-501/s/034750785961/scratchpad; Q=$S/q5; R=/Users/lap-01124/Documents/GIT/VD/DDTank41-Linux
OUT=$Q/$2.jsonl; rm -f $OUT $OUT.inject
pkill -f "road-proxy 127.0.0.1:16202" 2>/dev/null; kill $(cat $S/adl.pid 2>/dev/null) 2>/dev/null; pkill -9 -f "adl -profile" 2>/dev/null
docker rm -f ddtrs-game-1 >/dev/null 2>&1
$S/q.sh project_player34 < $Q/snap-player.sql || exit 1
$Q/game.sh $1 ddtank-game:rs-q5 || exit 1
docker stop ddtrs-fwd-road >/dev/null 2>&1
$R/rust/target/debug/road-proxy 127.0.0.1:16202 127.0.0.1:16402 $OUT $R/Road.Service/App.config > $Q/$2.proxy.log 2>&1 &
sleep 1
cd ~/Documents/GIT/VD/ddtank-android/air; AIR_SDK=$(cd ../../patch-tools/airsdk && pwd)
( "$AIR_SDK/bin/adl" -profile mobileDevice -screensize 720x1280:720x1280 build/app.xml build -- http://127.0.0.1:16400 rstestc1 "$(cat $S/center/stack/rstestc.pw)" 3600 > $S/adl.log 2>&1 & echo $! > $S/adl.pid )
# wait for the hall (s2c 16 EnterScene answer 94 / first room list) -> just wait for login success (1) + 25 s
for i in $(seq 1 120); do grep -q '"dir":"s2c","code":1,' $OUT 2>/dev/null && break; sleep 1; done
grep -q '"dir":"s2c","code":1,' $OUT || { echo "no login"; exit 1; }
sleep 25
inj(){ echo "$1 $2" >> $OUT.inject; sleep ${3:-2}; }
h(){ printf '%08x' $(( $1 & 0xffffffff )); }
inj 176 "$(h 4)$(h 1592)$(h 538)$(h 1595)$(h 1673)"
inj 181 "$(h 538)$(h 1)$(h 0)"
item="$(h 6124)$(h 1)000100""00""000100""$(h -1)"
inj 44 "$(h 4)$item$item$item$item" 3
inj 179 "$(h 538)$(h 0)"
inj 179 "$(h 1592)$(h 0)"
inj 179 "$(h 1595)$(h 0)"
inj 179 "$(h 8)$(h 0)"
inj 177 "$(h 1673)" 3
kill $(cat $S/adl.pid); pkill -9 -f "adl -profile"; sleep 8
pkill -f "road-proxy 127.0.0.1:16202"
$S/q.sh -B project_player34 -e "select QuestID,IsComplete,Condition1,Condition2,Condition3,Condition4,IsExist,RepeatFinish,RandDobule,date(CompletedDate) d from QuestData where UserID=1 order by QuestID; select Grade,GP,Gold,Money,GiftToken,Offer,hex(QuestSite),WeaklessGuildProgressStr,NewDay>now()-interval 1 hour nd from Sys_Users_Detail where UserID=1; select BagType,Place,TemplateID,Count,IsBinds,ValidDate,IsExist from Sys_Users_Goods where UserID=1 and IsExist=1 order by BagType,Place;" > $Q/$2.db.txt
echo done $2; grep -c . $OUT
