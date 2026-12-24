#!/usr/bin/env bash
# Shares tools, ports and versions with etappe1. Only one of the two can run at a time.
RUNTIME_DIR="${RUNTIME_DIR:-$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)/.runtime/etappe2}"
TOOLS_DIR="${TOOLS_DIR:-$(dirname "$RUNTIME_DIR")/tools}"
source "$(dirname "${BASH_SOURCE[0]}")/../../etappe1/portal/scripts/common.sh"

STAGE_DIR="$REPO_DIR/etappe2"
KEEPER_PORT=25610
SERVICES=(keeper level-a level-b proxy)
WORLD_LOCKED="${WORLD_LOCKED:-true}"
TOKENS_IN_KIT="${TOKENS_IN_KIT:-0}"

port_of() {
    case "$1" in
        keeper) echo $KEEPER_PORT ;;
        level-a) echo $LEVEL_A_PORT ;;
        level-b) echo $LEVEL_B_PORT ;;
        proxy) echo $PROXY_PORT ;;
        *) echo "Unknown service $1. Known: ${SERVICES[*]}" >&2; return 1 ;;
    esac
}

is_running() {
    [[ -f "$RUNTIME_DIR/$1.pid" ]] && kill -0 "$(cat "$RUNTIME_DIR/$1.pid")" 2>/dev/null
}
