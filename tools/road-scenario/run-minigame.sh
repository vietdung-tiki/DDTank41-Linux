#!/bin/bash
# run-minigame.sh <dotnet|rust> <label>: phase 5c minigames (chicken box 87, lucky star, chick activation 84), rstestc2 (UserID 3).
S=/private/tmp/claude-501/s/034750785961/scratchpad; Q=$S/q5; A=$S/c6; R=/Users/lap-01124/Documents/GIT/VD/DDTank41-Linux
OUT=$A/$2.jsonl; rm -f $OUT $OUT.inject
pkill -f "road-proxy 127.0.0.1:16202" 2>/dev/null; kill $(cat $S/adl.pid 2>/dev/null) 2>/dev/null; pkill -9 -f "adl -profile" 2>/dev/null
docker rm -f ddtrs-game-1 >/dev/null 2>&1
$S/q.sh project_player34 < $Q/snap-player.sql || exit 1
$S/q.sh project_player34 -e "update sys_users_eventprocess set Conditions=10 where UserID=3 and ActiveType=1; delete from sys_active_system_data where UserID=3; update sys_users_detail set Money=100000 where UserID=3; insert into chickactive_number(ActiveCode,UserID) values ('TESTCHICK00001',0); create temporary table t as select * from sys_users_goods where UserID=3 and IsExist=1 order by ItemID limit 1; update t set ItemID=(select max(ItemID)+1 from sys_users_goods), TemplateID=201192, Count=3, BagType=1, Place=1, IsBinds=1, ValidDate=0; insert into sys_users_goods select * from t;" || exit 1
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
inj 87 "$(h 10)" 3
inj 87 "$(h 15)" 3
inj 87 "$(h 13)$(h 0)" 3
inj 87 "$(h 13)$(h 0)" 3
inj 87 "$(h 11)$(h 1)" 3
inj 87 "$(h 14)" 3
inj 87 "$(h 12)" 3
inj 87 "$(h 31)" 3
inj 87 "$(h 33)" 9
inj 87 "$(h 34)" 3
inj 87 "$(h 33)" 1
inj 87 "$(h 33)" 9
inj 87 "$(h 34)" 3
inj 87 "$(h 32)" 2
inj 84 "$(h 2)$(h 3)" 3
inj 84 "$(h 2)$(h 1)000f54455354434849434b303030303100" 3
inj 84 "$(h 2)$(h 2)$(h 1)$(h 0)" 3
inj 84 "$(h 2)$(h 2)$(h 1)$(h 0)" 3
inj 84 "$(h 2)$(h 2)$(h 12)$(h 1)" 3
inj 84 "$(h 2)$(h 2)$(h 9)$(h 0)" 3
inj 84 "$(h 2)$(h 3)" 3
kill $(cat $S/adl.pid); pkill -9 -f "adl -profile"; sleep 8
pkill -f "road-proxy 127.0.0.1:16202"
$S/q.sh -B project_player34 -e "select UserID,canOpenCounts,canEagleEyeCounts,isShowAll,length(ChickActiveData),substring_index(ChickActiveData,',',2) ck,substring_index(ChickActiveData,',',-1) lv,LuckystarCoins,ActiveMoney from sys_active_system_data where UserID=3; select count(*),sum(IsSelected),sum(IsSeeded),sum(IsBinds),group_concat(Position order by Position) from new_chickenbox_data where UserID=3; select UserID from chickactive_number; select Money,MoneyLock,Gold,GiftToken from sys_users_detail where UserID=3; select BagType,Place,TemplateID>0,Count,IsBinds,ValidDate,IsExist from sys_users_goods where UserID=3 and IsExist=1 order by BagType,Place; select SenderID,Sender,ReceiverID,Title,Type,Annex1<>'' a1,Annex2<>'' a2,Annex3<>'' a3,Annex4<>'' a4,Annex5<>'' a5 from user_messages where ReceiverID=3 order by ID; select ActiveType,Conditions from sys_users_eventprocess where UserID=3 order by ActiveType;" > $A/$2.db.txt 2>&1
echo done $2; grep -c . $OUT
