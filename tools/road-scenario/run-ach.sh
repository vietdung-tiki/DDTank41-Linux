#!/bin/bash
# run.sh <dotnet|rust> <label>: achievement scenario (rstestc2, UserID 3) from the q5 snapshot.
S=/private/tmp/claude-501/s/034750785961/scratchpad; Q=$S/q5; A=$S/a5; R=/Users/lap-01124/Documents/GIT/VD/DDTank41-Linux
OUT=$A/$2.jsonl; rm -f $OUT $OUT.inject
pkill -f "road-proxy 127.0.0.1:16202" 2>/dev/null; kill $(cat $S/adl.pid 2>/dev/null) 2>/dev/null; pkill -9 -f "adl -profile" 2>/dev/null
docker rm -f ddtrs-game-1 >/dev/null 2>&1
$S/q.sh project_player34 < $Q/snap-player.sql || exit 1
$Q/game.sh $1 ${IMG:-ddtank-game:rs-a5} || exit 1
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
inj 230 "$(h 5081)" 3
inj 230 "$(h 5094)" 3
inj 230 "$(h 5094)" 3
inj 230 "$(h 999999)" 3
kill $(cat $S/adl.pid); pkill -9 -f "adl -profile"; sleep 8
pkill -f "road-proxy 127.0.0.1:16202"
$S/q.sh -B project_player34 -e "select RecordID,Total from Sys_Users_Record where UserID=3 order by RecordID; select AchievementID,IsComplete,date(CompletedDate) d from AchievementData where UserID=3 order by AchievementID; select NewTitleID,UserRank,Validate,IsExit,date(BeginDate),date(EndDate) from Sys_User_Rank where UserID=3 order by NewTitleID; select Grade,GP,Gold,AchievementPoint,FightPower,Win,Total,OnlineTime from Sys_Users_Detail where UserID=3;" > $A/$2.db.txt
echo done $2; grep -c . $OUT
