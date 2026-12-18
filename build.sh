#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
export ANDROID_HOME=${ANDROID_HOME:-$HOME/Android/Sdk}
BT=$ANDROID_HOME/build-tools/34.0.0
PLATFORM=$ANDROID_HOME/platforms/android-34/android.jar
B=build
rm -rf $B; mkdir -p $B/res $B/classes $B/dex $B/gen
$BT/aapt2 compile --dir res -o $B/res
$BT/aapt2 link -o $B/base.apk -I $PLATFORM --manifest AndroidManifest.xml \
  --min-sdk-version 26 --target-sdk-version 34 --java $B/gen $B/res/*.flat
javac -source 8 -target 8 -cp $PLATFORM -d $B/classes \
  $(find src -name '*.java') $(find $B/gen -name '*.java') 2>&1 | grep -v 'warning' || true
$BT/d8 --min-api 26 --lib $PLATFORM --output $B/dex $(find $B/classes -name '*.class')
cp $B/base.apk $B/unsigned.apk
# native binary is shipped as lib/arm64-v8a/libclime.so (stored, so it can be executed from nativeLibraryDir)
(cd $B/dex && zip -q -u ../unsigned.apk classes.dex)
zip -q -0 -u $B/unsigned.apk lib/arm64-v8a/libclime.so
for f in assets/*; do [ -f "$f" ] && zip -q -0 -u $B/unsigned.apk "$f"; done
$BT/zipalign -f -p 4 $B/unsigned.apk $B/aligned.apk
KS=$HOME/.nill-weather.keystore
[ -f "$KS" ] || keytool -genkeypair -keystore "$KS" -storepass nillweather -keypass nillweather \
  -alias nill -keyalg RSA -keysize 2048 -validity 36500 -dname "CN=Nill-Weather"
$BT/apksigner sign --ks "$KS" --ks-pass pass:nillweather --key-pass pass:nillweather \
  --out nill-weather.apk $B/aligned.apk
$BT/apksigner verify nill-weather.apk
ls -l nill-weather.apk
