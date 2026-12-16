#!/bin/bash
# run-laby.sh <dotnet|rust> <label>: labyrinth clean-out (131), gift (221), speed-hack ban (300), rstestc2 (UserID 3).
S=/private/tmp/claude-501/s/034750785961/scratchpad; Q=$S/q5; A=$S/c6; R=/Users/lap-01124/Documents/GIT/VD/DDTank41-Linux
OUT=$A/$2.jsonl; rm -f $OUT $OUT.inject
pkill -f "road-proxy 127.0.0.1:16202" 2>/dev/null; kill $(cat $S/adl.pid 2>/dev/null) 2>/dev/null; pkill -9 -f "adl -profile" 2>/dev/null
docker rm -f ddtrs-game-1 >/dev/null 2>&1
$S/q.sh project_player34 < $Q/snap-player.sql || exit 1
$S/q.sh project_player34 -e "update sys_users_detail set Money=100000, GiftToken=10000 where UserID=3; insert into sys_users_labyrinth(UserID,myProgress,myRanking,completeChallenge,isDoubleAward,currentFloor,accumulateExp,remainTime,currentRemainTime,cleanOutAllTime,cleanOutGold,tryAgainComplete,isInGame,isCleanOut,serverMultiplyingPower,LastDate,ProcessAward) values (3,4,0,0,0,3,0,0,0,0,50,0,0,0,0,now() - interval 1 day,'i-i-i-3'); create temporary table t as select * from sys_users_goods where UserID=3 and IsExist=1 order by ItemID limit 1; update t set ItemID=(select max(ItemID)+1 from sys_users_goods), TemplateID=11916, Count=3, BagType=1, Place=2, IsBinds=1, ValidDate=0; insert into sys_users_goods select * from t;" || exit 1
$Q/game.sh $1 ${IMG:-ddtank-game:rs-c6} || exit 1
docker stop ddtrs-fwd-road >/dev/null 2>&1
$R/rust/target/debug/road-proxy 127.0.0.1:16202 127.0.0.1:16402 $OUT $R/Road.Service/App.config > $A/$2.proxy.log 2>&1 &
sleep 1
cd ~/Documents/GIT/VD/ddtank-android/air; AIR_SDK=$(cd ../../patch-tools/airsdk && pwd)
( "$AIR_SDK/bin/adl" -profile mobileDevice -screensize 720x1280:720x1280 build/app.xml build -- http://127.0.0.1:16400 rstestc2 "$(cat $S/center/stack/rstestc.pw)" 3600 > $S/adl.log 2>&1 & echo $! > $S/adl.pid )
for i in $(seq 1 120); do grep -q '"dir":"s2c","code":1,' $OUT 2>/dev/null && break; sleep 1; done
grep -q '"dir":"s2c","code":1,' $OUT || { echo "no login"; exit 1; }
sleep 25
inj(){ echo "$1 $2" >> $OUT.inject; sleep ${3:-2}; }
h(){ printf '%08x' $(( $1 & 0xffffffff )); }
inj 131 "$(h 2)" 2
inj 131 "$(h 1)01" 2
inj 131 "$(h 3)" 5
inj 131 "$(h 4)" 3
inj 131 "$(h 5)" 2
inj 131 "$(h 6)" 2
inj 131 "$(h 6)" 2
inj 131 "$(h 9)0100" 2
inj 131 "$(h 7)" 2
inj 221 "0009527343656e74657200$(h 11187110)$(h 2)$(h 0)" 3
inj 221 "0006527344756f00$(h 11187110)$(h 2)$(h 0)" 2
inj 300 "$(h 0)" 5
kill $(cat $S/adl.pid); pkill -9 -f "adl -profile"; sleep 8
pkill -f "road-proxy 127.0.0.1:16202"
$S/q.sh -B project_player34 -e "select myProgress,myRanking,completeChallenge,isDoubleAward,currentFloor,accumulateExp,remainTime,currentRemainTime,cleanOutAllTime,cleanOutGold,tryAgainComplete,isInGame,isCleanOut,date(LastDate)=curdate() today,length(ProcessAward),left(ProcessAward,12) from sys_users_labyrinth where UserID=3; select UserID,Money,MoneyLock,Gold,GiftToken,GP,Grade,hardCurrency,charmGP,IsExist,ForbidDate>now() banned,ForbidReason from sys_users_detail order by UserID; select BagType,Place,TemplateID,Count,IsExist from sys_users_goods where UserID=3 and TemplateID=11916 order by ItemID; select SenderID,ReceiverID,TemplateID,Count from sys_users_gift; select SenderID,Sender,ReceiverID,Receiver,Title,Content,Type from user_messages where ReceiverID=1 order by ID; select Type,Content from sys_users_log where UserID=3 and Type in ('Speed','RemoveMoney') order by ID;" > $A/$2.db.txt 2>&1
echo done $2; grep -c . $OUT
