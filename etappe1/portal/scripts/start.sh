#!/usr/bin/env bash
# Starts the handover service, both levels and the proxy. Returns once all of them accept connections.
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"

START_TIMEOUT_SECONDS=60
JAVA="$(find_java)"
PLUGIN="$PORTAL_DIR/gate-plugin/target/wasm32-wasip3/release/gate_plugin.wasm"

for port in $PROXY_PORT $LEVEL_A_PORT $LEVEL_B_PORT $HANDOVER_PORT; do
    if is_open "$port"; then
        echo "Port $port is already in use. Run stop.sh first." >&2
        exit 1
    fi
done

mkdir -p "$RUNTIME_DIR"/{proxy,figures,logs}
SECRET_FILE="$RUNTIME_DIR/proxy/forwarding.secret"
[[ -f "$SECRET_FILE" ]] || (umask 077 && head -c 24 /dev/urandom | base64 | tr -d '\n/+=' > "$SECRET_FILE")

launch() {
    local name="$1" directory="$2" console
    shift 2
    console="$(console_of "$name")"
    [[ -p "$console" ]] || mkfifo -m 600 "$console"
    # Opened for reading and writing, so the program never sees an end of input.
    (cd "$directory" && exec setsid nohup "$@" > "$RUNTIME_DIR/logs/$name.log" 2>&1 <> "$console") &
    echo $! > "$RUNTIME_DIR/$name.pid"
}

wait_for() {
    local name="$1" port="$2" deadline=$((SECONDS + START_TIMEOUT_SECONDS))
    until is_open "$port"; do
        if ! kill -0 "$(cat "$RUNTIME_DIR/$name.pid")" 2>/dev/null || ((SECONDS > deadline)); then
            echo "$name did not start, see $RUNTIME_DIR/logs/$name.log" >&2
            exit 1
        fi
        sleep 0.2
    done
}

start_level() {
    local name="$1" port="$2" target="$3" gate_z="$4" arrival_z="$5" surface="$6"
    local directory="$RUNTIME_DIR/$name"
    local pack="$directory/world/datapacks/flat"
    mkdir -p "$directory/plugins" "$pack/data/minecraft/dimension"
    cp "$PLUGIN" "$directory/plugins/gate_plugin.wasm"
    cp "$PORTAL_DIR/config/pack.mcmeta" "$pack/pack.mcmeta"
    sed "s|@SURFACE@|$surface|" "$PORTAL_DIR/config/overworld.json" \
        > "$pack/data/minecraft/dimension/overworld.json"
    sed -e "s|@PORT@|$port|" -e "s|@SECRET@|$(cat "$SECRET_FILE")|" \
        -e "s|@NAME@|$name|" -e "s|@TARGET@|$target|" -e "s|@HANDOVER_PORT@|$HANDOVER_PORT|" \
        -e "s|@GATE_Z@|$gate_z|" -e "s|@ARRIVAL_Z@|$arrival_z|" \
        "$PORTAL_DIR/config/pumpkin.toml" > "$directory/pumpkin.toml"
    launch "$name" "$directory" "$PUMPKIN_DIR/target/release/pumpkin"
}

launch handover "$RUNTIME_DIR" "$REPO_DIR/target/release/handover" "127.0.0.1:$HANDOVER_PORT" figures
wait_for handover $HANDOVER_PORT
start_level level-a $LEVEL_A_PORT level-b 10 7.5 grass_block
start_level level-b $LEVEL_B_PORT level-a -10 -7.5 sand
cp "$PORTAL_DIR/config/velocity.toml" "$RUNTIME_DIR/proxy/velocity.toml"
mkdir -p "$RUNTIME_DIR/proxy/plugins/bStats"
echo "enabled=false" > "$RUNTIME_DIR/proxy/plugins/bStats/config.txt"
launch proxy "$RUNTIME_DIR/proxy" "$JAVA" -Xms256M -Xmx512M -jar "$TOOLS_DIR/$VELOCITY_JAR"
wait_for level-a $LEVEL_A_PORT
wait_for level-b $LEVEL_B_PORT
wait_for proxy $PROXY_PORT
echo "Ready on 127.0.0.1:$PROXY_PORT"
