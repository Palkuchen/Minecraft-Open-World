#!/usr/bin/env bash
# Starts a flat evening world for trying out the combat with a normal client. Ctrl+C stops it.
# usage: probe.sh PLAYER_NAME [--fresh]
source "$(dirname "${BASH_SOURCE[0]}")/../../etappe1/portal/scripts/common.sh"

readonly PLAYER="${1:?usage: probe.sh PLAYER_NAME [--fresh]}"
readonly PORT="${PORT:-25565}"
readonly PUMPKIN="${PUMPKIN:-$PUMPKIN_DIR/target/release/pumpkin}"
readonly PLUGIN="${PLUGIN:-$REPO_DIR/etappe3/plugin/target/wasm32-wasip3/release/combat_plugin.wasm}"
readonly WORLD_DIR="$RUNTIME_DIR/combat-probe"
readonly PACK="$WORLD_DIR/world/datapacks/flat"
readonly START_TIMEOUT_SECONDS=60

if [[ ! "$PLAYER" =~ ^[A-Za-z0-9_]{1,16}$ ]]; then
    echo "$PLAYER is not a Minecraft name" >&2
    exit 1
fi
for file in "$PUMPKIN" "$PLUGIN"; do
    [[ -f "$file" ]] || { echo "$file is missing, run setup.sh first" >&2; exit 1; }
done
if is_open "$PORT"; then
    echo "Port $PORT is already in use" >&2
    exit 1
fi

[[ "${2:-}" == "--fresh" ]] && rm -rf "$WORLD_DIR"
mkdir -p "$WORLD_DIR/plugins" "$PACK/data/minecraft/dimension"
cp "$PLUGIN" "$WORLD_DIR/plugins/combat_plugin.wasm"
cp "$PORTAL_DIR/config/pack.mcmeta" "$PACK/pack.mcmeta"
sed "s|@SURFACE@|grass_block|" "$PORTAL_DIR/config/overworld.json" \
    > "$PACK/data/minecraft/dimension/overworld.json"
sed "s|@PORT@|$PORT|" "$REPO_DIR/etappe3/config/pumpkin.toml" > "$WORLD_DIR/pumpkin.toml"

cd "$WORLD_DIR"
coproc SERVER { exec "$PUMPKIN" > server.log 2>&1; }
readonly SERVER_ID=$SERVER_PID
exec {console}>&"${SERVER[1]}"
stop() {
    echo stop >&"$console" 2>/dev/null || true
    wait "$SERVER_ID" 2>/dev/null || true
}
trap 'exit 0' INT TERM
trap stop EXIT

deadline=$((SECONDS + START_TIMEOUT_SECONDS))
until is_open "$PORT"; do
    if ! kill -0 "$SERVER_ID" 2>/dev/null || ((SECONDS > deadline)); then
        echo "The server did not start, see $WORLD_DIR/server.log" >&2
        exit 1
    fi
    sleep 0.2
done
# Figures keep their things after a death, because permadeath is switched off in this stage.
for command in \
    "gamerule keep_inventory true" "gamerule spawn_mobs false" \
    "gamerule advance_time false" "time set 12700" "weather clear" "op $PLAYER"; do
    echo "$command" >&"$console"
done
echo "Ready: join 127.0.0.1:$PORT as $PLAYER. Ctrl+C stops the server."
wait "$SERVER_ID"
