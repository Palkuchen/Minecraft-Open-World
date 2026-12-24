#!/usr/bin/env bash
# Loads a world saved by Minecraft into Pumpkin and compares every block with the original.
# usage: PUMPKIN=/path/to/pumpkin check.sh BLOCKS_JSON ORIGINAL_WORLD RUN_DIR
set -euo pipefail

readonly HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
readonly PUMPKIN="$(realpath "${PUMPKIN:?set PUMPKIN to the path of the Pumpkin binary}")"
readonly BLOCKS="$(realpath "$1")" ORIGINAL="$(realpath "$2")"
readonly DUMP_TIMEOUT_SECONDS=240
readonly REPO="$(cd "$HERE/../.." && pwd)"

mkdir -p "$3"
readonly RUN="$(realpath "$3")"
readonly SERVER="$RUN/server"
[[ -e "$SERVER" ]] && { echo "$SERVER already exists, use a new folder" >&2; exit 2; }

(cd "$HERE/dump-plugin" && cargo build --quiet --release)
(cd "$REPO" && cargo build --quiet --release -p map-tool)

mkdir -p "$SERVER/plugins"
"$REPO/target/release/map-tool" import "$ORIGINAL" "$SERVER/world"
rm -rf "$SERVER/world/datapacks/testmap"
cp "$HERE/config.toml" "$SERVER/pumpkin.toml"
cp "$HERE/dump-plugin/target/wasm32-wasip3/release/dump_plugin.wasm" "$SERVER/plugins/"

# Starts the server, waits for both dumps and stops it the normal way, so that it saves the world.
dump_world() {
    local name="$1" deadline=$((SECONDS + DUMP_TIMEOUT_SECONDS)) data=""
    find "$SERVER/plugins" -name '*.jsonl' -delete -o -name done -delete
    mkfifo "$RUN/$name.in"
    (cd "$SERVER" && exec "$PUMPKIN" < "$RUN/$name.in" > "$RUN/$name.log" 2>&1) &
    local pid=$!
    exec 3> "$RUN/$name.in"
    until data="$(dirname "$(find "$SERVER/plugins" -name done)")" && [[ "$data" != . ]]; do
        if ! kill -0 "$pid" 2>/dev/null || ((SECONDS > deadline)); then
            echo "no dump, see $RUN/$name.log" >&2
            kill "$pid" 2>/dev/null || true
            exit 2
        fi
        sleep 1
    done
    echo stop >&3
    exec 3>&-
    wait "$pid"
    rm "$RUN/$name.in"
    cp "$data/loaded.jsonl" "$RUN/$name-loaded.jsonl"
    cp "$data/ticked.jsonl" "$RUN/$name-ticked.jsonl"
}

dump_world first
dump_world restarted

compare() { "$REPO/target/release/map-tool" compare "$BLOCKS" "$ORIGINAL" "$RUN/$1.jsonl"; }

failed=0
echo "== must not deviate: original and server right after loading"
compare first-loaded || failed=1
echo "== must not deviate: server before and after saving and restarting"
"$REPO/target/release/map-tool" unchanged "$RUN/first-ticked.jsonl" "$RUN/restarted-loaded.jsonl" || failed=1
# Game logic may change blocks as soon as the server ticks, so these two are only shown.
echo "== for information: original and server after 30 seconds"
compare first-ticked || true
echo "== for information: original and restarted server after 30 seconds"
compare restarted-ticked || true
exit "$failed"
