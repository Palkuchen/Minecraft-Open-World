#!/usr/bin/env bash
# Restarts a level whose time stands still or which is gone. testserver.sh starts and stops this.
# Figures are safe: the keeper has them, and a death without a saved level does not count.
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"

readonly CHECK_SECONDS=10
readonly ANSWER_SECONDS=2
# Several in a row, so that a short overload does not count as standing still.
readonly PATIENCE=3
readonly RECENT_LINES=500

# Empty if the level never answered. An old answer looks like a time that stands still.
time_of() {
    tell_level "$1" "time query gametime"
    sleep "$ANSWER_SECONDS"
    tail -n "$RECENT_LINES" "$RUNTIME_DIR/logs/$1.log" |
        grep -ao "game time is [0-9]*" | tail -n 1 || true
}

revive() {
    echo "$(date '+%F %T') $1 $2, starting it again"
    "$TESTSERVER_DIR/scripts/service.sh" kill "$1" || true
    "$TESTSERVER_DIR/scripts/service.sh" start "$1" || true
}

declare -A last_time=([level-a]="" [level-b]="") standstills=([level-a]=0 [level-b]=0)

check() {
    local level="$1" now
    if ! is_running "$level"; then
        revive "$level" "is gone"
        return
    fi
    now="$(time_of "$level")"
    if [[ "$now" != "${last_time[$level]}" ]]; then
        last_time[$level]="$now"
        standstills[$level]=0
        return
    fi
    standstills[$level]=$((standstills[$level] + 1))
    if ((standstills[$level] >= PATIENCE)); then
        standstills[$level]=0
        revive "$level" "stands still"
    fi
}

while sleep "$CHECK_SECONDS"; do
    check level-a
    check level-b
done
