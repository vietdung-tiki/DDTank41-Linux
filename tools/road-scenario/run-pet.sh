#!/bin/bash
# run-pet.sh <dotnet|rust> <label>: pets (PET 68 sub-types), rstestc2 (UserID 3) at grade 30.
S=/private/tmp/claude-501/s/034750785961/scratchpad; Q=$S/q5; A=$S/c6; R=/Users/lap-01124/Documents/GIT/VD/DDTank41-Linux
OUT=$A/$2.jsonl; rm -f $OUT $OUT.inject
pkill -f "road-proxy 127.0.0.1:16202" 2>/dev/null; kill $(cat $S/adl.pid 2>/dev/null) 2>/dev/null; pkill -9 -f "adl -profile" 2>/dev/null
docker rm -f ddtrs-game-1 >/dev/null 2>&1
$S/q.sh project_player34 < $Q/snap-player.sql || exit 1
# goods: egg 200515 x2 (prop 45), food 334102 x25 (store 0), food x2 (prop 44), pet hammer 30001
# (equip 35), 11163 x5 (prop 41), 11162 x3 (prop 42), 201567 x5 (prop 43)
$S/q.sh project_player34 -e "update sys_users_detail set Money=100000, Grade=30, GP=3490849 where UserID=3;
create temporary table t as select * from sys_users_goods where UserID=3 and IsExist=1 order by ItemID limit 1;
set @m=(select max(ItemID) from sys_users_goods);
update t set ItemID=@m+1, TemplateID=200515, Count=2, BagType=1, Place=45, IsBinds=1, ValidDate=0, IsUsed=0; insert into sys_users_goods select * from t;
update t set ItemID=@m+2, TemplateID=334102, Count=25, BagType=12, Place=0; insert into sys_users_goods select * from t;
update t set ItemID=@m+3, TemplateID=334102, Count=2, BagType=1, Place=44; insert into sys_users_goods select * from t;
update t set ItemID=@m+4, TemplateID=30001, Count=1, BagType=0, Place=35; insert into sys_users_goods select * from t;
update t set ItemID=@m+5, TemplateID=11163, Count=5, BagType=1, Place=41; insert into sys_users_goods select * from t;
update t set ItemID=@m+6, TemplateID=11162, Count=3, BagType=1, Place=42; insert into sys_users_goods select * from t;
update t set ItemID=@m+7, TemplateID=201567, Count=5, BagType=1, Place=43; insert into sys_users_goods select * from t;" || exit 1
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
b(){ printf '%02x' $1; }
inj 68 "$(b 2)$(h 45)$(h 1)"               # AddPet egg -> slot 0
inj 68 "$(b 2)$(h 45)$(h 1)"               # AddPet egg -> slot 1
inj 68 "$(b 17)$(h 0)01"                   # FightPet slot 0
inj 68 "$(b 4)$(h 0)$(h 12)$(h 0)" 3       # FeedPet 25 food (store) -> level 15
inj 68 "$(b 4)$(h 44)$(h 1)$(h 1)"         # FeedPet from prop bag (StoreBag removal fails)
inj 68 "$(b 9)$(h 0)0004426f6200"          # RenamePet "Bob"
inj 68 "$(b 7)$(h 0)$(h 999)$(h 2)"        # EquipSkillPet 999 into slot 2
inj 68 "$(b 7)$(h 0)$(h 0)$(h 1)"          # EquipSkillPet 0 into slot 1
inj 68 "$(b 5)00"                          # RefreshPet view
inj 68 "$(b 5)01" 3                        # RefreshPet paid
inj 68 "$(b 6)$(h 0)" 3                    # AdoptPet 0 -> slot 2
inj 68 "$(b 20)$(h 0)$(h 35)$(h 0)" 3      # AddPetEquip hammer -> pet 0
inj 68 "$(b 21)$(h 0)$(h 0)" 3             # DelPetEquip type 0
inj 68 "$(b 20)$(h 0)$(h 35)$(h 0)" 3      # AddPetEquip again (item back in the bag?)
inj 68 "$(b 23)$(h 11163)$(h 2)" 3         # PetEvolution
inj 68 "$(b 22)$(h 11162)$(h 3)$(h 0)" 3   # PetRisingStar
inj 68 "$(b 33)$(h 1)$(h 2)$(h 2)" 3       # EatPet clothes with 2 stones
inj 68 "$(b 1)$(h 3)"                      # UpdatePet view self
inj 68 "$(b 1)$(h 1)"                      # UpdatePet view offline player 1
inj 68 "$(b 18)$(h 1)" 3                   # RevertPet slot 1
inj 68 "$(b 8)$(h 2)" 3                    # ReleasePet slot 2
inj 68 "$(b 33)$(h 0)$(h 1)$(h 1)$(h 1)$(h 100301)" 3  # EatPet weapon with pet slot 1
kill $(cat $S/adl.pid); pkill -9 -f "adl -profile"; sleep 8
pkill -f "road-proxy 127.0.0.1:16202"
$S/q.sh -B project_player34 -e "select ID>0 saved,TemplateID,Name,UserID,Level,GP,MaxGP,Hunger,PetHappyStar,MP,IsEquip,Place,IsExit,Skill,SkillEquip,currentStarExp,breakGrade,eQPets,AttackGrow>0 ag,Attack>0 a from sys_users_pet where UserID=3 order by ID; select BaseProp from sys_users_pet where UserID=3 order by ID; select count(*),sum(IsExit),min(Place),max(Place),sum(UserID=3) from adoptpetlist; select UserID,weaponExp,weaponLevel,clothesExp,clothesLevel,hatExp,hatLevel from sys_eat_pets where UserID=3; select Money,petScore,evolutionGrade,evolutionExp,Grade from sys_users_detail where UserID=3; select BagType,Place,TemplateID,Count,IsExist,IsUsed,IsBinds from sys_users_goods where UserID=3 and TemplateID in (200515,334102,30001,11163,11162,201567,334100,12656) order by ItemID;" > $A/$2.db.txt 2>&1
echo done $2; grep -c . $OUT
