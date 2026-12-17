#!/bin/bash
# bg-adl.sh <app id> <user> <password file> <log>: starts the AIR client (adl) for a scenario without
# taking the screen: a copy of build/app.xml with a normal window off-screen, then the focus goes back to
# the app that was in front. Prints adl's pid.
S=/private/tmp/claude-501/s/034750785961/scratchpad
AIR=~/Documents/GIT/VD/ddtank-android/air; AIR_SDK=$(cd $AIR/../../patch-tools/airsdk && pwd)
XML=$S/p4/bg-$1.xml
sed -e "s#<id>vd.ddtank.air</id>#<id>$1</id>#" -e 's#<fullScreen>true</fullScreen>#<fullScreen>false</fullScreen>#' \
    -e 's#<visible>true</visible>#<visible>true</visible><x>-3000</x><y>0</y>#' $AIR/build/app.xml > $XML
front=$(osascript -e 'tell application "System Events" to get bundle identifier of first process whose frontmost is true' 2>/dev/null)
cd $AIR
"$AIR_SDK/bin/adl" -profile mobileDevice -screensize 1200x800:1200x800 $XML build -- http://127.0.0.1:16400 $2 "$(cat $3)" 3600 > $4 2>&1 &
pid=$!
# give the focus back as soon as adl takes it (up to 15 s)
for i in $(seq 1 30); do
    sleep 0.5
    cur=$(osascript -e 'tell application "System Events" to get unix id of first process whose frontmost is true' 2>/dev/null)
    if [ "$cur" = "$pid" ] && [ -n "$front" ]; then
        osascript -e "tell application id \"$front\" to activate" >/dev/null 2>&1
        break
    fi
done
echo $pid
