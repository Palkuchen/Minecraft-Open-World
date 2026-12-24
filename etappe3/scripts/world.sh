#!/usr/bin/env bash
# Shared by the scripts that start the evening world: programs, world files and rules.
source "$(dirname "${BASH_SOURCE[0]}")/../../etappe1/portal/scripts/common.sh"

readonly PUMPKIN="${PUMPKIN:-$PUMPKIN_DIR/target/release/pumpkin}"
readonly PLUGIN="${PLUGIN:-$REPO_DIR/etappe3/plugin/target/wasm32-wasip3/release/combat_plugin.wasm}"

require_programs() {
    local file
    for file in "$PUMPKIN" "$PLUGIN"; do
        [[ -f "$file" ]] || { echo "$file is missing, run setup.sh first" >&2; exit 1; }
    done
}

require_free_port() {
    if is_open "$1"; then
        echo "Port $1 is already in use" >&2
        exit 1
    fi
}

# Puts the plugin and a flat world into the directory. The configuration is up to the caller.
prepare_world() {
    local directory="$1"
    local pack="$directory/world/datapacks/flat"
    mkdir -p "$directory/plugins" "$pack/data/minecraft/dimension"
    cp "$PLUGIN" "$directory/plugins/combat_plugin.wasm"
    cp "$PORTAL_DIR/config/pack.mcmeta" "$pack/pack.mcmeta"
    sed "s|@SURFACE@|grass_block|" "$PORTAL_DIR/config/overworld.json" \
        > "$pack/data/minecraft/dimension/overworld.json"
}

# Console commands for a calm evening. Figures keep their things after a death, because
# permadeath is switched off in this stage.
evening_rules() {
    printf '%s\n' "gamerule keep_inventory true" "gamerule spawn_mobs false" \
        "gamerule advance_time false" "time set 12700" "weather clear"
}
