#!/bin/bash
# run-farm.sh <dotnet|rust> <label>: the farm (FARM 81 sub-types) and pet 68/19, rstestc2 (UserID 3)
# at grade 30; the offline user 1 owns the farm stolen from.
S=/private/tmp/claude-501/s/034750785961/scratchpad; Q=$S/q5; A=$S/c6; R=/Users/lap-01124/Documents/GIT/VD/DDTank41-Linux
OUT=$A/$2.jsonl; rm -f $OUT $OUT.inject
pkill -f "road-proxy 127.0.0.1:16202" 2>/dev/null; kill $(cat $S/adl.pid 2>/dev/null) 2>/dev/null; pkill -9 -f "adl -profile" 2>/dev/null
docker rm -f ddtrs-game-1 >/dev/null 2>&1
$S/q.sh project_player34 < $Q/snap-player.sql || exit 1
# goods: seeds 332100 x5 (1 minute, gives 334104) and 332101 x3 (farm bag 13, places 0/1).
# User 1's field 0: ripe 332100 with 15 crops, field 2: ripe with 9, field 3: growing with 15
# (C# only lets growing crops be stolen).
$S/q.sh project_player34 -e "update sys_users_detail set Money=100000, GiftToken=0, Grade=30, GP=3490849 where UserID=3;
update sys_user_field set SeedID=332100, PlantTime='2026-01-01', GainCount=15 where FarmID=1 and FieldID=0;
update sys_user_field set SeedID=332100, PlantTime='2026-01-01', GainCount=9 where FarmID=1 and FieldID=2;
update sys_user_field set SeedID=332101, PlantTime=now(), FieldValidDate=240, GainCount=15 where FarmID=1 and FieldID=3;
create temporary table t as select * from sys_users_goods where UserID=3 and IsExist=1 order by ItemID limit 1;
set @m=(select max(ItemID) from sys_users_goods);
update t set ItemID=@m+1, TemplateID=332100, Count=5, BagType=13, Place=0, IsBinds=1, ValidDate=0, IsUsed=0; insert into sys_users_goods select * from t;
update t set ItemID=@m+2, TemplateID=332101, Count=3, BagType=13, Place=1; insert into sys_users_goods select * from t;" || exit 1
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
inj 81 "$(b 1)$(h 3)" 3                     # EnterFarm own (first adopt list)
inj 81 "$(b 2)00$(h 332100)$(h 0)"         # GrowFields 332100 -> field 0
inj 81 "$(b 2)00$(h 332101)$(h 1)"         # GrowFields 332101 -> field 1
inj 81 "$(b 2)00$(h 332100)$(h 9)"         # GrowFields -> field 9 (no field: NRE)
inj 81 "$(b 18)0001$(h 0)"                 # FarmGropFastforward Money, all fields (2 x 30)
inj 81 "$(b 4)$(h 3)$(h 0)" 3              # GainFields own field 0 (ripe: 10 crops)
inj 81 "$(b 4)$(h 3)$(h 5)"                # GainFields own field 5 (empty, not ripe)
inj 81 "$(b 7)$(h 1)"                      # KillCropField field 1
inj 81 "$(b 7)$(h 12)"                     # KillCropField field 12 (null: nothing)
inj 81 "$(b 6)$(h 2)$(h 8)$(h 9)$(h 168)" 3   # PayField 8,9 for a week (2 x 50)
inj 68 "$(b 19)00" 3                       # BuyPetExpItem (Money)
inj 81 "$(b 9)01$(h 332101)$(h 100000)$(h 1)$(h 1000)$(h -1)$(h 10)" 3  # HelperSwitchField on
inj 81 "$(b 8)$(h 720)" 3                  # HelperPayField a month (300)
inj 81 "$(b 9)00$(h 0)$(h 0)$(h 0)$(h 0)$(h 0)$(h 0)" 3  # HelperSwitchField off (1 crop mailed)
inj 81 "$(b 1)$(h 1)" 3                    # EnterFarm user 1 (offline)
inj 81 "$(b 4)$(h 1)$(h 0)" 3              # GainFields steal user 1 field 0 (ripe: refused)
inj 81 "$(b 4)$(h 1)$(h 3)" 3              # steal field 3 (growing: 15 -> 14)
inj 81 "$(b 4)$(h 1)$(h 1)"                # steal field 1 (no seed: NRE)
inj 81 "$(b 4)$(h 1)$(h 2)"                # steal field 2 (ripe, 9 left: refused)
inj 81 "$(b 16)"                           # ExitFarm
inj 81 "$(b 99)"                           # unknown sub-type
kill $(cat $S/adl.pid); pkill -9 -f "adl -profile"; sleep 8
pkill -f "road-proxy 127.0.0.1:16202"
$S/q.sh -B project_player34 -e "select ID>0 saved,FarmID,PayFieldMoney,PayAutoMoney,AutoValidDate,FarmerName,GainFieldId,KillCropId,isAutoId,isFarmHelper,buyExpRemainNum,isArrange from sys_user_farm order by FarmID; select FarmID,FieldID,SeedID,AccelerateTime,FieldValidDate,GainCount,IsExit,payFieldTime,datediff(PayTime,now()) pay from sys_user_field order by FarmID,FieldID; select count(*),sum(IsExit),min(Place),max(Place),group_concat(TemplateID order by Place) from adoptpetlist where UserID=3; select Money,GiftToken,IsFistGetPet,datediff(LastRefreshPet,now()) lr from sys_users_detail where UserID=3; select BagType,Place,TemplateID,Count,IsExist,IsBinds from sys_users_goods where UserID=3 and TemplateID in (332100,332101,334104,334108,334102,334111) order by ItemID; select Title,Content,Annex1 is not null and Annex1<>'' a1 from User_messages where ReceiverID=3 order by ID;" > $A/$2.db.txt 2>&1
echo done $2; grep -c . $OUT
