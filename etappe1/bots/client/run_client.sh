#!/usr/bin/env bash
# Joins a test server with the unmodified client on a virtual display.
# usage: run_client.sh CLIENT_DIR HOST:PORT OUTPUT_DIR [PLAYER_NAME]
set -euo pipefail

readonly CLIENT_DIR=$(realpath "$1") ADDRESS=$2 PLAYER=${4:-Camera}
mkdir -p "$3/game"
readonly OUTPUT=$(realpath "$3")
readonly SCREEN_SIZE=1280x720 DISPLAY_NUMBER=:97
readonly JAVA=${JAVA:-/usr/lib/jvm/java-25-openjdk-amd64/bin/java}
readonly OFFLINE_UUID=00000000-0000-0000-0000-000000000000

cat > "$OUTPUT/game/options.txt" <<OPTIONS
onboardAccessibility:false
skipMultiplayerWarning:true
joinedFirstServer:true
tutorialStep:none
pauseOnLostFocus:false
renderDistance:8
maxFps:30
enableVsync:false
narrator:0
soundCategory_master:0.0
OPTIONS

Xvfb "$DISPLAY_NUMBER" -screen 0 "${SCREEN_SIZE}x24" +extension GLX +render -noreset >"$OUTPUT/xvfb.log" 2>&1 &
trap 'kill $(jobs -p) 2>/dev/null || true' EXIT
trap 'exit 143' TERM INT
export DISPLAY=$DISPLAY_NUMBER LIBGL_ALWAYS_SOFTWARE=1 SDL_VIDEO_FORCE_EGL=1
sleep 1

cd "$OUTPUT/game"
"$JAVA" -Xmx2G --enable-native-access=ALL-UNNAMED \
    --add-exports java.base/jdk.internal.misc=ALL-UNNAMED \
    -cp "$(cat "$CLIENT_DIR/classpath.txt")" net.minecraft.client.main.Main \
    --username "$PLAYER" --version 26.4 --gameDir . \
    --assetsDir "$CLIENT_DIR/assets" --assetIndex "$(cat "$CLIENT_DIR/asset_index.txt")" \
    --uuid "$OFFLINE_UUID" --accessToken 0 --versionType test \
    --width "${SCREEN_SIZE%x*}" --height "${SCREEN_SIZE#*x}" \
    --quickPlayMultiplayer "$ADDRESS" >"$OUTPUT/client.log" 2>&1 &
wait $!
