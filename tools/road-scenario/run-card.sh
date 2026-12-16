#!/bin/bash
# run-card.sh <dotnet|rust> <label>: cards (216, 196, 18, 204), rstestc2 (UserID 3).
S=/private/tmp/claude-501/s/034750785961/scratchpad; Q=$S/q5; A=$S/c6; R=/Users/lap-01124/Documents/GIT/VD/DDTank41-Linux
OUT=$A/$2.jsonl; rm -f $OUT $OUT.inject
pkill -f "road-proxy 127.0.0.1:16202" 2>/dev/null; kill $(cat $S/adl.pid 2>/dev/null) 2>/dev/null; pkill -9 -f "adl -profile" 2>/dev/null
docker rm -f ddtrs-game-1 >/dev/null 2>&1
$S/q.sh project_player34 < $Q/snap-player.sql || exit 1
$S/q.sh project_player34 -e "update sys_users_detail set Money=100000 where UserID=3; insert into sys_users_card(UserID,TemplateID,Place,Count,Attack,Defence,Agility,Luck,Level,CardGP,isFirstGet) values (3,314102,6,50,0,0,0,0,0,0,1),(3,314103,7,10,30,20,10,5,21,4000,0),(3,314103,0,0,30,20,10,5,21,4000,0); create temporary table t as select * from sys_users_goods where UserID=3 and IsExist=1 order by ItemID limit 1; update t set ItemID=(select max(ItemID)+1 from sys_users_goods), TemplateID=20101, Count=3, BagType=0, Place=31, IsBinds=1, ValidDate=0; insert into sys_users_goods select * from t;" || exit 1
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
inj 216 "$(h 2)$(h 31)$(h 3)" 2
inj 216 "$(h 3)$(h 6)" 2
inj 216 "$(h 0)$(h 6)$(h 1)" 2
inj 216 "$(h 0)$(h 6)$(h 2)" 2
inj 216 "$(h 0)$(h 1)$(h 1)" 2
inj 216 "$(h 0)$(h 6)$(h 8)" 2
inj 196 "$(h 0)$(h 7)" 2
inj 196 "$(h 1)$(h 7)" 2
inj 18 "$(h 3)" 2
inj 18 "$(h 1)" 2
inj 216 "$(h 1)$(h 20)" 2
inj 204 "" 2
inj 216 "$(h 4)$(h 0)$(h 0)" 2
inj 216 "$(h 0)$(h 5)$(h 5)" 2
inj 216 "$(h 0)$(h 8)$(h 9)" 2
inj 216 "$(h 3)$(h 2)" 2
inj 216 "$(h 0)$(h 9)$(h 10)" 3
kill $(cat $S/adl.pid); pkill -9 -f "adl -profile"; sleep 8
pkill -f "road-proxy 127.0.0.1:16202"
$S/q.sh -B project_player34 -e "select CardID>0 saved,TemplateID,Place,Count>=0 cnt_nonneg,Count=0 c0,Attack,Defence,Agility,Luck,Guard,Damage,AttackReset>0 ar,Level>0 lv,isFirstGet from sys_users_card where UserID=3 order by TemplateID,Place,CardID; select Money,GP,Grade,FightPower>0 from sys_users_detail where UserID=3; select BagType,Place,TemplateID,Count,IsExist from sys_users_goods where UserID=3 and TemplateID=20101 order by ItemID;" > $A/$2.db.txt 2>&1
echo done $2; grep -c . $OUT
