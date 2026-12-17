#!/bin/bash
# run.sh <dotnet|rust> <label>: phase 5c scenario (rstestc2, UserID 3) from the q5 snapshot.
S=/private/tmp/claude-501/s/034750785961/scratchpad; Q=$S/q5; A=$S/c5; R=/Users/lap-01124/Documents/GIT/VD/DDTank41-Linux
OUT=$A/$2.jsonl; rm -f $OUT $OUT.inject
pkill -f "road-proxy 127.0.0.1:16202" 2>/dev/null; kill $(cat $S/adl.pid 2>/dev/null) 2>/dev/null; pkill -9 -f "adl -profile" 2>/dev/null
docker rm -f ddtrs-game-1 >/dev/null 2>&1
$S/q.sh project_player34 < $Q/snap-player.sql || exit 1
$S/q.sh project_player34 -e "update sys_users_eventprocess set Conditions=10 where UserID=3 and ActiveType=1; delete from sys_active_system_data where UserID=3;" || exit 1
$Q/game.sh $1 ${IMG:-ddtank-game:rs-c5} || exit 1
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
inj 13 "$(h 0)" 3
inj 13 "$(h 0)" 3
inj 13 "$(h 2)" 3
inj 13 "$(h 2)" 3
inj 13 "$(h 3)" 3
inj 13 "$(h 5)" 3
inj 103 "" 3
inj 258 "$(h 1)$(h 1)" 3
inj 258 "$(h 1)$(h 2)" 3
inj 259 "$(h 0)" 3
inj 5 "" 3
kill $(cat $S/adl.pid); pkill -9 -f "adl -profile"; sleep 8
pkill -f "road-proxy 127.0.0.1:16202"
$S/q.sh -B project_player34 -e "select Type,TemplateID,IsExist,ValidDate,Value,ValidCount,Data from user_buff where UserID=3 order by Type; select UserID,canOpenCounts,canEagleEyeCounts,isShowAll,ChickActiveData,LuckystarCoins,ActiveMoney from sys_active_system_data where ID>(select max(ID)-3 from sys_active_system_data) order by ID; select UserID,UserAwardLog,DayLog from dailyloglist where UserID=3; select ActiveType,Conditions,AwardGot from sys_users_eventprocess where UserID=3 order by ActiveType; select DayLoginCount,date(LastAward),date(LastGetEgg),IsGetAward,Gold,Money,GiftToken from sys_users_detail where UserID=3; select BagType,Place,TemplateID,Count,IsBinds,ValidDate,IsExist from sys_users_goods where UserID=3 and IsExist=1 order by BagType,Place; select SenderID,ReceiverID,Title,Type,Annex1<>'' a1,Annex2<>'' a2,Annex3<>'' a3,Annex4<>'' a4,Annex5<>'' a5 from user_messages where ReceiverID=3 order by ID; select Type,Value from dailyrecordinfo where UserID=3;" > $A/$2.db.txt 2>&1
echo done $2; grep -c . $OUT
