#!/usr/bin/env bash
# Town, second level, combat and permadeath on one server.
source "$(dirname "${BASH_SOURCE[0]}")/scripts/common.sh"
source "$TESTSERVER_DIR/scripts/guests.sh"
source "$REPO_DIR/etappe2/scripts/lifecycle.sh"

readonly USAGE="usage: testserver.sh start [--guests] | stop | status | reset
       testserver.sh guests | invite NAME... | uninvite NAME...
start           for trying it out, any name may join, but only from this machine
start --guests  checks every account and lets in invited players only
LISTEN=0.0.0.0 testserver.sh start --guests   accepts connections from outside"
readonly MODE_FILE="$RUNTIME_DIR/mode"
readonly STOP_ORDER=(proxy level-a level-b keeper)

is_loopback() {
    [[ "$1" == 127.0.0.1 ]]
}

is_any_running() {
    local name
    for name in "${SERVICES[@]}"; do
        ! is_running "$name" || return 0
    done
    return 1
}

start() {
    local name
    export GUESTS_ONLY=false LISTEN="${LISTEN:-127.0.0.1}"
    case "${1:-}" in
        --guests) GUESTS_ONLY=true ;;
        "") is_loopback "$LISTEN" || fail "Without --guests anybody could join with any name" ;;
        *) fail "$USAGE" ;;
    esac
    is_loopback "$LISTEN" || ((EUID != 0)) || fail "Do not run this for others as root"
    ! is_any_running || fail "It is already running, stop it first"
    for name in "${SERVICES[@]}"; do
        if ! "$TESTSERVER_DIR/scripts/service.sh" start "$name"; then
            stop
            exit 1
        fi
    done
    launch watchdog "$RUNTIME_DIR" /dev/null "$TESTSERVER_DIR/scripts/watchdog.sh"
    echo "$LISTEN:$PROXY_PORT, invited players only: $GUESTS_ONLY" > "$MODE_FILE"
    echo "Ready on $(cat "$MODE_FILE")"
}

stop() {
    local name
    # First, or it would start the levels again.
    end watchdog TERM
    for name in "${STOP_ORDER[@]}"; do
        "$TESTSERVER_DIR/scripts/service.sh" stop "$name"
    done
}

status() {
    local name
    for name in "${SERVICES[@]}" watchdog; do
        if is_running "$name"; then echo "$name: running"; else echo "$name: stopped"; fi
    done
    ! is_running proxy || cat "$MODE_FILE"
}

# Guests stay, but everything else begins again.
reset() {
    ! is_any_running || fail "Stop it first"
    rm -rf "${RUNTIME_DIR:?}/level-a" "${RUNTIME_DIR:?}/level-b" "${RUNTIME_DIR:?}/logs"
    rm -f "${RUNTIME_DIR:?}/figures.db" "${RUNTIME_DIR:?}/figures.db-wal" "${RUNTIME_DIR:?}/figures.db-shm"
    echo "All figures are gone and both levels are new"
}

change_guests() {
    local change="$1" name failed=0
    shift
    (($# > 0)) || fail "$USAGE"
    umask 077
    mkdir -p "$RUNTIME_DIR"
    for name in "$@"; do
        ("$change" "$name") || failed=1
    done
    # Levels read the list again and throw out everybody who is no longer on it.
    for name in level-a level-b; do
        ! is_running "$name" || tell_level "$name" "whitelist reload"
    done
    return "$failed"
}

readonly ACTION="${1:-}"
(($# == 0)) || shift
case "$ACTION" in
    start) start "$@" ;;
    stop) stop ;;
    status) status ;;
    reset) reset ;;
    guests) list_guests ;;
    invite | uninvite) change_guests "$ACTION" "$@" ;;
    *) fail "$USAGE" ;;
esac
