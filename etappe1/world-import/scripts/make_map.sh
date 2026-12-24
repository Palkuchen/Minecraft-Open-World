#!/usr/bin/env bash
# Builds the test map with the real client: creates a world, runs the data pack and saves.
# usage: make_map.sh CLIENT_DIR BLOCKS_JSON OUTPUT_DIR
# The clicks fit version 26.4 in a window of 1280x720 with GUI scale 2.
set -euo pipefail

readonly REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
readonly CLIENT="$(realpath "$1")" BLOCKS="$(realpath "$2")"
readonly JAVA="${JAVA:-java}" SEED=26 WORLD_NAME=testmap
readonly MENU_SECONDS=90 WORLD_SECONDS=180 BUILD_SECONDS=600 SAVE_SECONDS=120
export DISPLAY=:98 LIBGL_ALWAYS_SOFTWARE=1 SDL_VIDEO_FORCE_EGL=1

mkdir -p "$3/game"
readonly OUTPUT="$(realpath "$3")"
readonly GAME="$OUTPUT/game" LOG="$OUTPUT/client.log"
readonly WORLD="$GAME/saves/$WORLD_NAME"
[[ -e "$WORLD" ]] && { echo "$WORLD already exists, use a new folder" >&2; exit 2; }

(cd "$REPO" && cargo build --quiet --release -p map-tool)
cat > "$GAME/options.txt" <<'OPTIONS'
onboardAccessibility:false
tutorialStep:none
pauseOnLostFocus:false
renderDistance:6
simulationDistance:5
maxFps:10
enableVsync:false
narrator:0
guiScale:2
soundCategory_master:0.0
OPTIONS

trap 'kill $(jobs -p) 2>/dev/null || true' EXIT

wait_until() {
    local seconds="$1" deadline=$((SECONDS + $1))
    shift
    until "$@"; do
        kill -0 "$CLIENT_PID" || { echo "the client stopped, see $LOG" >&2; exit 2; }
        ((SECONDS < deadline)) || {
            import -window root "$OUTPUT/timeout.png" || true
            echo "gave up after $seconds seconds: $*" >&2
            exit 2
        }
        sleep 1
    done
}

is_saved() {
    awk '/Stopping singleplayer server/ { stopping = 1 }
        stopping && /Saving chunks .*the_nether/ { saved = 1 }
        END { exit !saved }' "$LOG"
}

click() {
    xdotool mousemove "$1" "$2"
    sleep 0.5
    xdotool click 1
    sleep 2
}

Xvfb "$DISPLAY" -screen 0 1280x720x24 +extension GLX +render -noreset >/dev/null 2>&1 &
sleep 2
(cd "$GAME" && exec "$JAVA" -Xmx3G --enable-native-access=ALL-UNNAMED \
    --add-exports java.base/jdk.internal.misc=ALL-UNNAMED \
    -cp "$(cat "$CLIENT/classpath.txt")" net.minecraft.client.main.Main \
    --username Builder --version 26.4 --gameDir . --assetsDir "$CLIENT/assets" \
    --assetIndex "$(cat "$CLIENT/asset_index.txt")" --uuid 00000000-0000-0000-0000-000000000000 \
    --accessToken 0 --versionType test --width 1280 --height 720 > "$LOG" 2>&1) &
readonly CLIENT_PID=$!

wait_until "$MENU_SECONDS" grep -q "Created: .*textures/atlas" "$LOG"
sleep 15
click 640 295                                     # Singleplayer
click 640 156                                     # name of the world
xdotool key ctrl+a
xdotool type --delay 80 "$WORLD_NAME"
click 640 211                                     # game mode: survival, hardcore, creative
click 640 211
click 640 27                                      # tab "World"
click 960 212                                     # seed
xdotool type --delay 80 "$SEED"
click 480 687                                     # Create New World
wait_until "$WORLD_SECONDS" grep -q "joined the game" "$LOG"
sleep 10

"$REPO/target/release/map-tool" pack "$BLOCKS" "$WORLD"
xdotool key t
sleep 1
xdotool type --delay 80 "/reload"
xdotool key Return
wait_until "$BUILD_SECONDS" grep -q "testmap finished" "$LOG"
sleep 5
xdotool key Escape
sleep 2
click 640 407                                     # Save and Quit to Title
wait_until "$SAVE_SECONDS" is_saved
sleep 5
echo "$WORLD"
