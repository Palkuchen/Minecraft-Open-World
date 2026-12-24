#!/usr/bin/env bash
# Films the weapon, the dash and the normal enemy of etappe3 with a real client.
# usage: PUMPKIN=/path/to/pumpkin film_combat.sh CLIENT_DIR OUTPUT_DIR
set -euo pipefail

readonly HERE=$(cd "$(dirname "$0")" && pwd)
readonly CLIENT_DIR=$1 OUTPUT=$2
export PUMPKIN=${PUMPKIN:?set PUMPKIN to the path of the Pumpkin binary}
export PORT=${PORT:-25710} DISPLAY=:97
readonly PLAYER=Camera FILM_SECONDS=32 SETTLE_SECONDS=4
readonly STRIKES_BEFORE_DODGE=3 ROUNDS=5 STRIKE_PAUSE=0.65 DASH_SECONDS=0.5 RETURN_SECONDS=0.8

say() {
    xdotool key t
    sleep 0.4
    xdotool type --delay 15 "$1"
    sleep 0.2
    xdotool key Return
    sleep 0.5
}

wait_for() {
    until grep -q "$1" "$2" 2>/dev/null; do sleep 1; done
}

mkdir -p "$OUTPUT"
"$HERE/../../../etappe3/scripts/probe.sh" "$PLAYER" --fresh >"$OUTPUT/server.txt" 2>&1 &
trap 'kill $(jobs -p) 2>/dev/null || true' EXIT
wait_for "^Ready" "$OUTPUT/server.txt"
"$HERE/run_client.sh" "$CLIENT_DIR" "127.0.0.1:$PORT" "$OUTPUT" "$PLAYER" &
wait_for "$PLAYER joined the game" "$HERE/../../../.runtime/combat-probe/server.log"
sleep "$SETTLE_SECONDS"

say "/tp @s 0 64 0 90 8"
say "/probe waffe"
ffmpeg -loglevel error -y -f x11grab -framerate 30 -video_size 1280x720 -i "$DISPLAY" \
    -t "$FILM_SECONDS" -c:v libx264 -preset ultrafast -crf 20 "$OUTPUT/combat.mp4" &
readonly CAMERA=$!
sleep 0.5
xdotool key f
sleep 1
xdotool keydown d
sleep 0.3
xdotool key f
sleep 0.6
xdotool keyup d
say "/tp @s 0 64 0 90 12"
say "/probe gegner"
# Without a movement key the dash goes backwards. Walking makes up for it.
for _ in $(seq "$ROUNDS"); do
    for _ in $(seq "$STRIKES_BEFORE_DODGE"); do
        xdotool click 1
        sleep "$STRIKE_PAUSE"
    done
    xdotool key f
    sleep "$DASH_SECONDS"
    xdotool keydown w
    sleep "$RETURN_SECONDS"
    xdotool keyup w
done
# The player stands still from here on, until the enemy wins.
wait "$CAMERA"
