#!/usr/bin/env bash
# Runs the evening world for invited friends. It checks every Minecraft account and lets in guests only.
source "$(dirname "${BASH_SOURCE[0]}")/world.sh"

readonly USAGE="usage: friends.sh start [--fresh] | stop | status | guests | invite NAME... | uninvite NAME...
LISTEN=0.0.0.0 friends.sh start   accepts connections from outside, the default is this machine only"
readonly LISTEN="${LISTEN:-127.0.0.1}"
readonly PORT="${PORT:-25565}"
readonly WORLD_DIR="$RUNTIME_DIR/friends"
readonly PID_FILE="$WORLD_DIR/server.pid"
readonly CONSOLE="$WORLD_DIR/console"
readonly GUEST_FILE="$WORLD_DIR/data/whitelist.json"
readonly START_TIMEOUT_SECONDS=60
readonly STOP_TIMEOUT_SECONDS=30
readonly GUEST_TIMEOUT_SECONDS=15

fail() {
    echo "$1" >&2
    exit 1
}

# After a restart of the computer the number may belong to another program, so its folder counts too.
is_running() {
    [[ -f "$PID_FILE" && "/proc/$(cat "$PID_FILE")/cwd" -ef "$WORLD_DIR" ]]
}

require_running() {
    is_running || fail "The server is not running, start it first"
}

# Waits until the given command succeeds.
wait_until() {
    local seconds="$1" deadline
    shift
    deadline=$((SECONDS + seconds))
    until "$@"; do
        ((SECONDS < deadline)) || return 1
        sleep 0.2
    done
}

has_settled() {
    is_open "$PORT" || ! is_running
}

has_stopped() {
    ! is_running
}

is_guest() {
    grep -qis "\"name\": \"$1\"" "$GUEST_FILE"
}

is_no_guest() {
    ! is_guest "$1"
}

start() {
    ((EUID != 0)) || fail "Do not run a server for others as root, use a normal account"
    is_running && fail "The server is already running"
    require_programs
    require_free_port "$PORT"
    [[ "${1:-}" == "--fresh" ]] && rm -rf "$WORLD_DIR/world"
    # The log and the guest list hold names and addresses of other people.
    umask 077
    prepare_world "$WORLD_DIR"
    sed "s|@ADDRESS@|$LISTEN:$PORT|" "$REPO_DIR/etappe3/config/friends.toml" > "$WORLD_DIR/pumpkin.toml"
    [[ -p "$CONSOLE" ]] || mkfifo "$CONSOLE"
    # Opened for reading and writing, so the server never sees an end of input.
    (cd "$WORLD_DIR" && exec setsid nohup "$PUMPKIN" > server.log 2>&1 <> "$CONSOLE") &
    echo $! > "$PID_FILE"
    if ! wait_until "$START_TIMEOUT_SECONDS" has_settled || ! is_running; then
        stop
        fail "The server did not start, see $WORLD_DIR/server.log"
    fi
    evening_rules > "$CONSOLE"
    echo "Ready on $LISTEN:$PORT, only for invited players"
}

stop() {
    if is_running; then
        echo stop > "$CONSOLE"
        wait_until "$STOP_TIMEOUT_SECONDS" has_stopped || kill -9 "$(cat "$PID_FILE")"
    fi
    rm -f "$PID_FILE" "$CONSOLE"
}

# Asks the server to change its guest list and checks the result in the file it writes.
change_guests() {
    local command="$1" expectation="$2" name failed=0
    shift 2
    (($# > 0)) || fail "$USAGE"
    require_running
    for name in "$@"; do
        if [[ ! "$name" =~ ^[A-Za-z0-9_]{1,16}$ ]]; then
            echo "$name is not a Minecraft name" >&2
            failed=1
            continue
        fi
        echo "whitelist $command $name" > "$CONSOLE"
        if wait_until "$GUEST_TIMEOUT_SECONDS" "$expectation" "$name"; then
            echo "$command: $name"
        else
            echo "$command $name did not work. Is the name right, and is Mojang reachable?" >&2
            failed=1
        fi
    done
    return "$failed"
}

guests() {
    [[ -f "$GUEST_FILE" ]] || return 0
    sed -n 's/.*"name": "\(.*\)".*/\1/p' "$GUEST_FILE"
}

status() {
    if is_running; then
        echo "Running on $(sed -n 's/^address = "\(.*\)"$/\1/p' "$WORLD_DIR/pumpkin.toml")"
    else
        echo "Not running"
    fi
}

readonly ACTION="${1:-}"
(($# == 0)) || shift
case "$ACTION" in
    start) start "$@" ;;
    stop) stop ;;
    status) status ;;
    guests) guests ;;
    invite) change_guests add is_guest "$@" ;;
    uninvite) change_guests remove is_no_guest "$@" ;;
    *) fail "$USAGE" ;;
esac
