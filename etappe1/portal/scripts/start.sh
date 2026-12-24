#!/usr/bin/env bash
# Starts the handover service, both levels and the proxy. Returns once all of them accept connections.
# LANDSCAPE=FOLDER uses a world imported with map-tool on both levels instead of the flat test world.
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"

START_TIMEOUT_SECONDS=60
LANDSCAPE="${LANDSCAPE:-}"
declare -A PACK_NAMES=([flat]=flat [landscape]=evening)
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

prepare_flat() {
    local pack="$1/world/datapacks/flat" surface="$2"
    mkdir -p "$pack/data/minecraft/dimension"
    cp "$PORTAL_DIR/config/pack.mcmeta" "$pack/pack.mcmeta"
    sed "s|@SURFACE@|$surface|" "$PORTAL_DIR/config/overworld.json" \
        > "$pack/data/minecraft/dimension/overworld.json"
}

prepare_landscape() {
    [[ -d "$1/world" ]] && return
    cp -r "$LANDSCAPE" "$1/world"
    mkdir -p "$1/world/datapacks"
    cp -r "$REPO_DIR/etappe4/landscape/datapack" "$1/world/datapacks/evening"
}

start_level() {
    local name="$1" port="$2" target="$3" surface="$4" pack="$5"
    local gate_x="$6" ground_y="$7" gate_z="$8" arrival_z="$9" start_z="${10}"
    local directory="$RUNTIME_DIR/$name"
    mkdir -p "$directory/plugins"
    "prepare_$pack" "$directory" "$surface"
    cp "$PLUGIN" "$directory/plugins/gate_plugin.wasm"
    sed -e "s|@PORT@|$port|" -e "s|@SECRET@|$(cat "$SECRET_FILE")|" -e "s|@PACK@|${PACK_NAMES[$pack]}|" \
        -e "s|@NAME@|$name|" -e "s|@TARGET@|$target|" -e "s|@HANDOVER_PORT@|$HANDOVER_PORT|" \
        -e "s|@GATE_X@|$gate_x|" -e "s|@GROUND_Y@|$ground_y|" -e "s|@GATE_Z@|$gate_z|" \
        -e "s|@ARRIVAL_Z@|$arrival_z|" -e "s|@START_Z@|$start_z|" \
        "$PORTAL_DIR/config/pumpkin.toml" > "$directory/pumpkin.toml"
    launch "$name" "$directory" "$PUMPKIN_DIR/target/release/pumpkin"
}

launch handover "$RUNTIME_DIR" "$REPO_DIR/target/release/handover" "127.0.0.1:$HANDOVER_PORT" figures
wait_for handover $HANDOVER_PORT
if [[ -n "$LANDSCAPE" ]]; then
    # A flat spot in the river valley. It only fits the sample landscape stored with the project files.
    start_level level-a $LEVEL_A_PORT level-b none landscape 28 70 23 20.5 20.5
    start_level level-b $LEVEL_B_PORT level-a none landscape 28 70 23 20.5 20.5
else
    start_level level-a $LEVEL_A_PORT level-b grass_block flat 0 64 10 7.5 0.5
    start_level level-b $LEVEL_B_PORT level-a sand flat 0 64 -10 -7.5 0.5
fi
cp "$PORTAL_DIR/config/velocity.toml" "$RUNTIME_DIR/proxy/velocity.toml"
mkdir -p "$RUNTIME_DIR/proxy/plugins/bStats"
echo "enabled=false" > "$RUNTIME_DIR/proxy/plugins/bStats/config.txt"
launch proxy "$RUNTIME_DIR/proxy" "$JAVA" -Xms256M -Xmx512M -jar "$TOOLS_DIR/$VELOCITY_JAR"
wait_for level-a $LEVEL_A_PORT
wait_for level-b $LEVEL_B_PORT
wait_for proxy $PROXY_PORT
echo "Ready on 127.0.0.1:$PROXY_PORT"
