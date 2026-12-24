#!/usr/bin/env bash
# Films a real client walking through the portal from level A to level B.
# Needs the running environment of etappe1/portal.
# usage: film_portal.sh CLIENT_DIR OUTPUT_DIR
set -euo pipefail

readonly HERE=$(cd "$(dirname "$0")" && pwd)
readonly CLIENT_DIR=$1 OUTPUT=$2
readonly ADDRESS=127.0.0.1:25565 PLAYER=Cam$$
readonly BOTS=${BOTS:-$HERE/../target/debug/etappe1-bots}
readonly LOAD_SECONDS=30 WALK_SECONDS=3 FILM_SECONDS=6

"$BOTS" place --name "$PLAYER" --address "$ADDRESS" --run-dir "$OUTPUT/place"
"$HERE/run_client.sh" "$CLIENT_DIR" "$ADDRESS" "$OUTPUT" "$PLAYER" &
readonly CLIENT_PID=$!
trap 'kill $CLIENT_PID 2>/dev/null || true' EXIT
export DISPLAY=:97
sleep "$LOAD_SECONDS"

import -window root "$OUTPUT/before.png"
ffmpeg -loglevel error -y -f x11grab -framerate 30 -video_size 1280x720 -i "$DISPLAY" \
    -t "$FILM_SECONDS" -c:v libx264 -preset ultrafast -crf 18 "$OUTPUT/walk.mp4" &
readonly FILM_PID=$!
sleep 1
xdotool keydown w
sleep "$WALK_SECONDS"
xdotool keyup w
wait "$FILM_PID"
import -window root "$OUTPUT/after.png"
