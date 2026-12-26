#!/usr/bin/env bash
# Shares ports, tools and the keeper with etappe2. Only one of the two can run at a time.
RUNTIME_DIR="${RUNTIME_DIR:-$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)/.runtime/testserver}"
source "$(dirname "${BASH_SOURCE[0]}")/../../../etappe2/scripts/common.sh"

TESTSERVER_DIR="$REPO_DIR/etappe4/testserver"
WORLDS_DIR="${WORLDS_DIR:-$(dirname "$RUNTIME_DIR")/worlds}"
GUEST_FILE="$RUNTIME_DIR/guests.json"
MAX_PLAYERS="${MAX_PLAYERS:-10}"

fail() {
    echo "$1" >&2
    exit 1
}

# The world that a level gets a copy of.
world_of() {
    case "$1" in
        level-a) echo town ;;
        level-b) echo landscape ;;
    esac
}

# Runs a command on the console of a level. Opened for reading too, because writing alone would
# wait forever if the level is gone.
tell_level() {
    printf '%s\n' "$2" 1<> "$RUNTIME_DIR/$1/console"
}
