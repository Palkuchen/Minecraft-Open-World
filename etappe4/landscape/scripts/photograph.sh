#!/usr/bin/env bash
# Generates the landscape, puts it on a test server and takes a picture from every viewpoint.
# usage: PUMPKIN=/path/to/pumpkin photograph.sh SEED CLIENT_DIR NEW_RUN_DIR [NAME_FILTER]
# CLIENT_DIR comes from etappe1/bots/client/fetch_client.py.
set -euo pipefail

readonly HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
readonly REPO="$(cd "$HERE/../.." && pwd)"
readonly PUMPKIN="$(realpath "${PUMPKIN:?set PUMPKIN to the path of the Pumpkin binary}")"
readonly JAVA="${JAVA:-/usr/lib/jvm/java-25-openjdk-amd64/bin/java}"
readonly SEED="$1" CLIENT="$(realpath "$2")" FILTER="${4:-.}"
readonly PLAYER=Camera ADDRESS=127.0.0.1:25705
readonly START_SECONDS=60 JOIN_SECONDS=180
readonly SETTLE_SECONDS="${SETTLE_SECONDS:-25}"
readonly SIZE="${SIZE:-1600x900}"
export DISPLAY="${CAMERA_DISPLAY:-:96}" LIBGL_ALWAYS_SOFTWARE=1 SDL_VIDEO_FORCE_EGL=1

[[ -e "$3" ]] && { echo "$3 already exists, use a new folder" >&2; exit 2; }
mkdir -p "$3"/{server,game,pictures}
readonly RUN="$(realpath "$3")"
readonly SERVER="$RUN/server"

(cd "$REPO" && cargo build --quiet --release -p landscape -p map-tool)
"$REPO/target/release/landscape" "$SEED" "$RUN/built"
"$REPO/target/release/map-tool" import "$RUN/built" "$SERVER/world"
mkdir -p "$SERVER/world/datapacks"
cp -r "$HERE/datapack" "$SERVER/world/datapacks/evening"
cp "$HERE/scripts/pumpkin.toml" "$SERVER/pumpkin.toml"
cp "$HERE/scripts/options.txt" "$RUN/game/options.txt"

trap 'kill $(jobs -p) 2>/dev/null || true' EXIT

wait_for_text() {
    local seconds="$1" text="$2" file="$3" deadline=$((SECONDS + $1))
    until grep -q "$text" "$file" 2>/dev/null; do
        ((SECONDS < deadline)) || { echo "no '$text' in $file after $seconds seconds" >&2; exit 1; }
        sleep 1
    done
}

mkfifo "$SERVER/console"
exec 3<> "$SERVER/console"
(cd "$SERVER" && exec "$PUMPKIN" < console > "$RUN/server.log" 2>&1) &
deadline=$((SECONDS + START_SECONDS))
until (exec 4<> "/dev/tcp/${ADDRESS/://}") 2>/dev/null; do
    ((SECONDS < deadline)) || { echo "the server did not start, see $RUN/server.log" >&2; exit 1; }
    sleep 1
done

Xvfb "$DISPLAY" -screen 0 "${SIZE}x24" +extension GLX +render -noreset > /dev/null 2>&1 &
sleep 1
(cd "$RUN/game" && exec "$JAVA" -Xmx4G --enable-native-access=ALL-UNNAMED \
    --add-exports java.base/jdk.internal.misc=ALL-UNNAMED \
    -cp "$(cat "$CLIENT/classpath.txt")" net.minecraft.client.main.Main \
    --username "$PLAYER" --version 26.4 --gameDir . --assetsDir "$CLIENT/assets" \
    --assetIndex "$(cat "$CLIENT/asset_index.txt")" --uuid 00000000-0000-0000-0000-000000000000 \
    --accessToken 0 --versionType test --width "${SIZE%x*}" --height "${SIZE#*x}" \
    --quickPlayMultiplayer "$ADDRESS" > "$RUN/client.log" 2>&1) &
wait_for_text "$JOIN_SECONDS" "$PLAYER.*joined\|joined.*$PLAYER" "$RUN/server.log"
sleep 10
echo "gamemode spectator $PLAYER" >&3
xdotool key F1

grep -E "$FILTER" "$RUN/built/viewpoints.txt" | while read -r name x y z yaw pitch; do
    echo "tp $PLAYER $x $y $z $yaw $pitch" >&3
    sleep "$SETTLE_SECONDS"
    import -window root "$RUN/pictures/$name.png"
    echo "$name"
done
echo stop >&3
