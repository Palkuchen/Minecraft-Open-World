#!/usr/bin/env bash
# Builds the town and packs it with a server, ready to walk through.
# usage: PUMPKIN=/path/to/pumpkin package.sh NEW_FOLDER
set -euo pipefail

readonly HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
readonly REPO="$(cd "$HERE/../../.." && pwd)"
readonly PUMPKIN="$(realpath "${PUMPKIN:?set PUMPKIN to the path of the Pumpkin binary}")"
readonly SPAWN="2 65 0 90 0" PORT=25565 START_SECONDS=120

[[ -e "$1" ]] && { echo "$1 already exists, use a new folder" >&2; exit 2; }
mkdir -p "$1"
readonly TOUR="$(realpath "$1")"
readonly WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

(cd "$REPO" && cargo build --quiet --release -p map-tool)
node "$HERE/tools/build.js" --world "$WORK/built"
"$REPO/target/release/map-tool" import "$WORK/built" "$TOUR/world"
mkdir -p "$TOUR/world/datapacks"
cp -r "$REPO/etappe4/landscape/datapack" "$TOUR/world/datapacks/evening"
cp "$HERE/server/pumpkin.toml" "$HERE/server/start.sh" "$PUMPKIN" "$TOUR/"

# Pumpkin picks a random spawn for a new world, so the first start sets it to the deck of the ferry, facing the town.
mkfifo "$WORK/console"
(cd "$TOUR" && exec ./pumpkin < "$WORK/console" > "$WORK/server.log" 2>&1) &
readonly SERVER=$!
exec 3> "$WORK/console"
deadline=$((SECONDS + START_SECONDS))
until (exec 4<> "/dev/tcp/127.0.0.1/$PORT") 2>/dev/null; do
    ((SECONDS < deadline)) || { cat "$WORK/server.log" >&2; kill "$SERVER"; exit 1; }
    sleep 1
done
echo "setworldspawn $SPAWN" >&3
sleep 2
echo stop >&3
exec 3>&-
wait "$SERVER"
rm -rf "$TOUR/logs"
grep -i "spawn" "$WORK/server.log" || true
