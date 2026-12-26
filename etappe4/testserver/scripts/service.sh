#!/usr/bin/env bash
# Usage: service.sh start|stop|kill keeper|level-a|level-b|proxy
# "kill" ends the service without any warning, like a crash or a power failure.
# Settings for start: GUESTS_ONLY, LISTEN, MAX_PLAYERS, MEMORY_LIMIT_MB. See testserver.sh.
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"
source "$REPO_DIR/etappe2/scripts/lifecycle.sh"

GUESTS_ONLY="${GUESTS_ONLY:-false}"
LISTEN="${LISTEN:-127.0.0.1}"
MEMORY_LIMIT_MB="${MEMORY_LIMIT_MB:-2048}"
LOGIN_PAUSE_MS=1000
KILLED_FIRST=1000
WASM=target/wasm32-wasip3/release
PLUGINS=(
    "$REPO_DIR/etappe2/level-plugin/$WASM/level_plugin.wasm"
    "$REPO_DIR/etappe3/plugin/$WASM/combat_plugin.wasm"
)
MONITOR_PLUGIN="$REPO_DIR/monitor/plugin/$WASM/monitor_plugin.wasm"

# Both levels ask the same guest list, because players can reach them in any order.
link_guest_list() {
    [[ -f "$GUEST_FILE" ]] || echo "[]" > "$GUEST_FILE"
    mkdir -p "$1/data"
    ln -sfn "$GUEST_FILE" "$1/data/whitelist.json"
}

start_level() {
    local name="$1" directory="$RUNTIME_DIR/$1"
    mkdir -p "$directory/plugins"
    [[ -d "$directory/world" ]] || cp -r "$WORLDS_DIR/$(world_of "$name")" "$directory/world"
    # The keeper knows what lies on the ground. A second copy in the world would double it.
    find "$directory/world" -type d -name entities -prune -exec rm -r {} +
    cp "${PLUGINS[@]}" "$directory/plugins/"
    [[ ! -f "$MONITOR_PLUGIN" ]] || cp "$MONITOR_PLUGIN" "$directory/plugins/"
    link_guest_list "$directory"
    cat "$TESTSERVER_DIR/config/pumpkin.toml" "$TESTSERVER_DIR/config/$name.toml" |
        sed -e "s|@PORT@|$(port_of "$name")|" -e "s|@SECRET@|$(forwarding_secret)|" \
            -e "s|@KEEPER_PORT@|$KEEPER_PORT|" -e "s|@GUESTS_ONLY@|$GUESTS_ONLY|" \
            -e "s|@MAX_PLAYERS@|$MAX_PLAYERS|" > "$directory/pumpkin.toml"
    [[ -p "$directory/console" ]] || mkfifo "$directory/console"
    ulimit -d "$((MEMORY_LIMIT_MB * 1024))"
    # Pumpkin holds both ends of the pipe, so it stays open while nobody writes a command.
    launch "$name" "$directory" "$directory/console" "$PUMPKIN_DIR/target/release/pumpkin"
}

# Nothing grows or withers, so the land stays as it was built.
set_game_rules() {
    tell_level "$1" "gamerule random_tick_speed 0"
    tell_level "$1" "gamerule show_advancement_messages false"
}

start_proxy() {
    local directory="$RUNTIME_DIR/proxy" login_pause=0
    # Bots on this machine all share one address.
    [[ "$GUESTS_ONLY" == false ]] || login_pause=$LOGIN_PAUSE_MS
    forwarding_secret > /dev/null
    mkdir -p "$directory/plugins/bStats"
    echo "enabled=false" > "$directory/plugins/bStats/config.txt"
    sed -e "s|@ADDRESS@|$LISTEN:$PROXY_PORT|" -e "s|@GUESTS_ONLY@|$GUESTS_ONLY|" \
        -e "s|@MAX_PLAYERS@|$MAX_PLAYERS|" -e "s|@LOGIN_PAUSE_MS@|$login_pause|" \
        -e "s|@LEVEL_A_PORT@|$LEVEL_A_PORT|" -e "s|@LEVEL_B_PORT@|$LEVEL_B_PORT|" \
        "$TESTSERVER_DIR/config/velocity.toml" > "$directory/velocity.toml"
    # PROXY_OPTIONS lets a test replace Mojang.
    # shellcheck disable=SC2086
    launch proxy "$directory" /dev/null "$(find_java)" -Xms128M -Xmx384M ${PROXY_OPTIONS:-} \
        -jar "$TOOLS_DIR/$VELOCITY_JAR"
}

start() {
    ! is_open "$(port_of "$1")" || fail "The port of $1 is already in use"
    # Logs and the guest list hold names and addresses of other people.
    umask 077
    mkdir -p "$RUNTIME_DIR/logs"
    # If memory runs out, Linux stops these before other programs on the same computer.
    echo "$KILLED_FIRST" > /proc/self/oom_score_adj
    case "$1" in
        keeper)
            KEEPER_ADDRESS="127.0.0.1:$KEEPER_PORT" KEEPER_DATABASE="$RUNTIME_DIR/figures.db" \
                launch keeper "$RUNTIME_DIR" /dev/null "$REPO_DIR/target/release/keeper"
            ;;
        level-a | level-b) start_level "$1" ;;
        proxy) start_proxy ;;
    esac
    wait_for "$1"
    [[ "$1" != level-* ]] || set_game_rules "$1"
}

action="${1:-}"
name="${2:-}"
port_of "$name" > /dev/null
case "$action" in
    start) start "$name" ;;
    stop) end "$name" TERM ;;
    kill) end "$name" KILL ;;
    *) fail "Usage: service.sh start|stop|kill NAME" ;;
esac
