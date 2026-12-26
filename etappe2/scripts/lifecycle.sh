#!/usr/bin/env bash
# Starting, awaiting and ending one service. Needs common.sh.

START_TIMEOUT_SECONDS=60
STOP_TIMEOUT_SECONDS=20

launch() {
    local name="$1" directory="$2" input="$3"
    shift 3
    (cd "$directory" && exec setsid nohup "$@" >> "$RUNTIME_DIR/logs/$name.log" 2>&1 <> "$input") &
    echo $! > "$RUNTIME_DIR/$name.pid"
}

wait_for() {
    local name="$1" port deadline=$((SECONDS + START_TIMEOUT_SECONDS))
    port="$(port_of "$name")"
    until is_open "$port"; do
        if ! is_running "$name" || ((SECONDS > deadline)); then
            echo "$name did not start, see $RUNTIME_DIR/logs/$name.log" >&2
            exit 1
        fi
        sleep 0.1
    done
}

forwarding_secret() {
    local file="$RUNTIME_DIR/proxy/forwarding.secret"
    mkdir -p "$RUNTIME_DIR/proxy"
    [[ -f "$file" ]] || (umask 077 && head -c 24 /dev/urandom | base64 | tr -d '\n/+=' > "$file")
    cat "$file"
}

wait_until_gone() {
    local pid="$1" deadline=$((SECONDS + STOP_TIMEOUT_SECONDS))
    while kill -0 "$pid" 2>/dev/null; do
        ((SECONDS <= deadline)) || return 1
        sleep 0.05
    done
}

end() {
    local name="$1" signal="$2" pid
    [[ -f "$RUNTIME_DIR/$name.pid" ]] || return 0
    pid="$(cat "$RUNTIME_DIR/$name.pid")"
    kill "-$signal" "$pid" 2>/dev/null || true
    if ! wait_until_gone "$pid"; then
        echo "$name does not stop, killing it" >&2
        kill -9 "$pid"
    fi
    rm "$RUNTIME_DIR/$name.pid"
}
