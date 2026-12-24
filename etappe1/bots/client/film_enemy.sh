#!/usr/bin/env bash
# Films the test enemy with a real client.
# usage: PUMPKIN=/path/to/pumpkin film_enemy.sh CLIENT_DIR OUTPUT_DIR
set -euo pipefail

readonly HERE=$(cd "$(dirname "$0")" && pwd)
readonly CLIENT_DIR=$1 OUTPUT=$2 PUMPKIN=${PUMPKIN:?set PUMPKIN to the path of the Pumpkin binary}
readonly ADDRESS=127.0.0.1:25702 PLAYER=Camera
readonly BOTS=${BOTS:-$HERE/../target/debug/etappe1-bots}
readonly PLUGIN=${PLUGIN:-$HERE/../../enemy/plugin/target/wasm32-wasip3/release/enemy_plugin.wasm}
readonly STAGE_SECONDS=20 FILM_SECONDS=8 SETTLE_SECONDS=3

mkdir -p "$OUTPUT"
"$BOTS" enemy-stage --pumpkin "$PUMPKIN" --plugin "$PLUGIN" --name "$PLAYER" \
    --seconds "$STAGE_SECONDS" --run-dir "$OUTPUT/stage" >"$OUTPUT/stage.log" 2>&1 &
readonly STAGE_PID=$!
trap 'kill $(jobs -p) 2>/dev/null || true' EXIT
until grep -q "^waiting for" "$OUTPUT/stage.log"; do
    kill -0 "$STAGE_PID"
    sleep 1
done
"$HERE/run_client.sh" "$CLIENT_DIR" "$ADDRESS" "$OUTPUT" "$PLAYER" &
until grep -q "^\[ok\] join" "$OUTPUT/stage.log"; do
    kill -0 "$STAGE_PID"
    sleep 1
done
sleep "$SETTLE_SECONDS"
ffmpeg -loglevel error -y -f x11grab -framerate 30 -video_size 1280x720 -i :97 \
    -t "$FILM_SECONDS" -c:v libx264 -preset ultrafast -crf 18 "$OUTPUT/enemy.mp4"
# The stage stops its server when its time is over.
wait "$STAGE_PID"
