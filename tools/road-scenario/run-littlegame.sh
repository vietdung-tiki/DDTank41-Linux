#!/bin/bash
# run-littlegame.sh <dotnet|rust> <label>: LittleGame (LITTLEGAME_COMMAND 166), rstestc2 (UserID 3) at
# grade 30. LittleGameStartHourse is set to the current hour, so GameServer.LittleGameScan opens the
# game at the next minute; the bogus to click are picked from the LoadComplete packet.
# Do not start it after minute 53 (the game would close at the next hour).
S=/private/tmp/claude-501/s/034750785961/scratchpad; Q=$S/q5; A=$S/c6; R=/Users/lap-01124/Documents/GIT/VD/DDTank41-Linux
OUT=$A/$2.jsonl; rm -f $OUT $OUT.inject
[ "$(date +%M)" -le 53 ] || { echo "too close to the next hour"; exit 1; }
pkill -f "road-proxy 127.0.0.1:16202" 2>/dev/null; kill $(cat $S/adl.pid 2>/dev/null) 2>/dev/null; pkill -9 -f "adl -profile" 2>/dev/null
docker rm -f ddtrs-game-1 >/dev/null 2>&1
$S/q.sh project_player34 < $Q/snap-player.sql || exit 1
$S/q.sh project_player34 -e "update sys_users_detail set Score=0, Grade=30, GP=3490849 where UserID=3;
update server_config set Value='$(date +%-H)' where Name='LittleGameStartHourse';" || exit 1
$Q/game.sh $1 ${IMG:-ddtank-game:rs-c6} || exit 1
docker stop ddtrs-fwd-road >/dev/null 2>&1
$R/rust/target/debug/road-proxy 127.0.0.1:16202 127.0.0.1:16402 $OUT $R/Road.Service/App.config > $A/$2.proxy.log 2>&1 &
sleep 1
cd ~/Documents/GIT/VD/ddtank-android/air; AIR_SDK=$(cd ../../patch-tools/airsdk && pwd)
( "$AIR_SDK/bin/adl" -profile mobileDevice -screensize 720x1280:720x1280 build/app.xml build -- http://127.0.0.1:16400 rstestc2 "$(cat $S/center/stack/rstestc.pw)" 3600 > $S/adl.log 2>&1 & echo $! > $S/adl.pid )
for i in $(seq 1 120); do grep -q '"dir":"s2c","code":1,' $OUT 2>/dev/null && break; sleep 1; done
grep -q '"dir":"s2c","code":1,' $OUT || { echo "no login"; exit 1; }
sleep 20
inj(){ echo "$1 $2" >> $OUT.inject; sleep ${3:-2}; }
h(){ printf '%08x' $(( $1 & 0xffffffff )); }
b(){ printf '%02x' $1; }
# pick <models...>: the id (hex) of the first bogu of those models in the last LoadComplete (166/3)
pick(){ python3 - "$OUT" "$@" <<'PY'
import json,sys,struct
last=None
for l in open(sys.argv[1]):
    j=json.loads(l)
    if j['dir']=='s2c' and j['code']==166 and j['hex'][40:42]=='03': last=bytes.fromhex(j['hex'][40:])
if last is None: print('7fffffff'); sys.exit()
o=1
def i32():
    global o; v=struct.unpack('>i',last[o:o+4])[0]; o+=4; return v
def s():
    global o; n=struct.unpack('>h',last[o:o+2])[0]; v=last[o+2:o+1+n].decode('utf8','replace'); o+=2+n; return v
for _ in range(i32()):
    oid,x,y,kind=i32(),i32(),i32(),i32()
    if kind==1:
        for _ in range(3): i32()
        s(); o+=1; i32(); o+=1; s(); s(); s(); i32(); i32(); i32(); i32(); o+=1
        for _ in range(i32()):
            a=s(); i32()
            if a=='livingInhale': s(); s(); i32(); i32(); i32()
            elif a=='livingUnInhale': s(); s()
    else:
        s(); model=s(); o+=1; i32(); i32(); n=i32()
        for _ in range(n):
            a=s(); i32()
            if a=='livingInhale': s(); s(); i32(); i32(); i32()
            elif a=='livingUnInhale': s(); s()
        if model in sys.argv[2:]: print('%08x'%oid); sys.exit()
print('7fffffff')
PY
}
inj 166 "$(b 2)"                            # EnterWorld before the game opens: "Sự kiện chưa mở."
for i in $(seq 1 100); do grep -q '"dir":"s2c","code":80,' $OUT && break; sleep 1; done
grep -q '"dir":"s2c","code":80,' $OUT || { echo "game did not open"; }
sleep 2
inj 166 "$(b 2)"                            # EnterWorld (2 + AddPlayerToAll)
inj 166 "$(b 3)"                            # LoadCompleted (everything in ScenariObjects)
S1=$(pick bogu1 bogu2); M1=$(pick bogu4 bogu8); B1=$(pick bogu6 bogu7)
echo "small $S1 medium $M1 big $B1" > $A/$2.picks
inj 166 "$(b 32)$(h 1)$(h 2)$(h 300)$(h 400)$(h 5)"   # Move to 300,400
inj 166 "$(b 33)$(h 1)$(h 2)"               # PosSync (nothing)
inj 166 "$(b 65)$S1$(h 500)$(h 100)$(h 300)$(h 400)"  # Click small: rightUp
inj 166 "$(b 64)$(h 200)$S1"                # ReportScore 200: livingDie, removed, Score += 200
inj 166 "$(b 65)$(h 3)$(h 1)$(h 1)$(h 2)$(h 2)"       # Click on the player's own key (nothing)
inj 166 "$(b 66)$(h 3)"                     # CancelClick on a player key: "Oh yeah ..."
inj 166 "$(b 66)$(h 12345)"                 # CancelClick unknown key
inj 166 "$(b 65)$M1$(h 100)$(h 500)$(h 300)$(h 400)"  # Click medium: leftDown
inj 166 "$(b 66)$M1" 12                     # CancelClick: bogu stands; the escaping timers fire
inj 166 "$(b 65)$B1$(h 300)$(h 400)$(h 300)$(h 400)"  # Click big, same x: no direction (bogugiveup)
inj 166 "$(b 3)"                            # LoadCompleted with a caught bogu and a queued action
inj 166 "$(b 2)"                            # EnterWorld again: duplicate key (two subscriptions)
inj 166 "$(b 66)$B1"                        # CancelClick: the second dequeue throws
inj 166 "$(b 4)"                            # LeaveWorld
inj 166 "$(b 4)"                            # LeaveWorld again (playerCount -1)
inj 166 "$(b 99)"                           # unknown sub-type
inj 166 "$(b 32)$(h 1)"                     # Move with a short packet
kill $(cat $S/adl.pid); pkill -9 -f "adl -profile"; sleep 8
pkill -f "road-proxy 127.0.0.1:16202"
$S/q.sh -B project_player34 -e "select Score,Grade from sys_users_detail where UserID=3;" > $A/$2.db.txt 2>&1
docker logs ddtrs-game-1 > /dev/null 2>&1
echo done $2; grep -c . $OUT
