#!/usr/bin/env bash
# Usage: service.sh start|stop|kill keeper|level-a|level-b|proxy
# "kill" ends the service without any warning, like a crash or a power failure.
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"
source "$STAGE_DIR/scripts/lifecycle.sh"

PLUGIN="$STAGE_DIR/level-plugin/target/wasm32-wasip3/release/level_plugin.wasm"
MONITOR_PLUGIN="$REPO_DIR/monitor/plugin/target/wasm32-wasip3/release/monitor_plugin.wasm"

start_level() {
    local name="$1" target="$2" gate_z="$3" arrival_z="$4" surface="$5"
    local directory="$RUNTIME_DIR/$name"
    local pack="$directory/world/datapacks/flat"
    mkdir -p "$directory/plugins" "$pack/data/minecraft/dimension"
    # The keeper knows what lies on the ground. A second copy in the world would double it.
    find "$directory/world" -type d -name entities -prune -exec rm -r {} +
    cp "$PLUGIN" "$directory/plugins/level_plugin.wasm"
    [[ ! -f "$MONITOR_PLUGIN" ]] || cp "$MONITOR_PLUGIN" "$directory/plugins/monitor_plugin.wasm"
    cp "$PORTAL_DIR/config/pack.mcmeta" "$pack/pack.mcmeta"
    sed "s|@SURFACE@|$surface|" "$PORTAL_DIR/config/overworld.json" \
        > "$pack/data/minecraft/dimension/overworld.json"
    sed -e "s|@PORT@|$(port_of "$name")|" -e "s|@SECRET@|$(forwarding_secret)|" \
        -e "s|@NAME@|$name|" -e "s|@TARGET@|$target|" -e "s|@KEEPER_PORT@|$KEEPER_PORT|" \
        -e "s|@GATE_Z@|$gate_z|" -e "s|@ARRIVAL_Z@|$arrival_z|" \
        -e "s|@WORLD_LOCKED@|$WORLD_LOCKED|" -e "s|@TOKENS_IN_KIT@|$TOKENS_IN_KIT|" \
        "$STAGE_DIR/config/pumpkin.toml" > "$directory/pumpkin.toml"
    [[ -p "$directory/console" ]] || mkfifo "$directory/console"
    # Pumpkin holds both ends of the pipe, so it stays open while nobody writes a command.
    launch "$name" "$directory" "$directory/console" "$PUMPKIN_DIR/target/release/pumpkin"
}

start_proxy() {
    local directory="$RUNTIME_DIR/proxy"
    forwarding_secret > /dev/null
    mkdir -p "$directory/plugins/bStats"
    echo "enabled=false" > "$directory/plugins/bStats/config.txt"
    sed -e 's|^motd.*|motd = "Etappe 2"|' -e 's|^try.*|try = ["level-a", "level-b"]|' \
        "$PORTAL_DIR/config/velocity.toml" > "$directory/velocity.toml"
    launch proxy "$directory" /dev/null \
        "$(find_java)" -Xms256M -Xmx512M -jar "$TOOLS_DIR/$VELOCITY_JAR"
}

start() {
    if is_open "$(port_of "$1")"; then
        echo "The port of $1 is already in use" >&2
        exit 1
    fi
    mkdir -p "$RUNTIME_DIR/logs"
    case "$1" in
        keeper)
            KEEPER_ADDRESS="127.0.0.1:$KEEPER_PORT" KEEPER_DATABASE="$RUNTIME_DIR/figures.db" \
                launch keeper "$RUNTIME_DIR" /dev/null "$REPO_DIR/target/release/keeper"
            ;;
        level-a) start_level level-a level-b 10 7.5 grass_block ;;
        level-b) start_level level-b level-a -10 -7.5 sand ;;
        proxy) start_proxy ;;
    esac
    wait_for "$1"
}

action="${1:-}"
name="${2:-}"
port_of "$name" > /dev/null
case "$action" in
    start) start "$name" ;;
    stop) end "$name" TERM ;;
    kill) end "$name" KILL ;;
    *) echo "Usage: service.sh start|stop|kill NAME" >&2; exit 1 ;;
esac
