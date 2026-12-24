#!/usr/bin/env bash
# Builds the bots and runs every scenario once. Fails if one of them fails.
# usage: PUMPKIN=/path/to/pumpkin run_all.sh
set -euo pipefail

cd "$(dirname "$0")"
readonly PORTAL_SCRIPTS=../portal/scripts
readonly PUMPKIN=${PUMPKIN:?set PUMPKIN to the path of the Pumpkin binary}
readonly ROUNDS=${ROUNDS:-10} LOAD_SECONDS=${LOAD_SECONDS:-60}

cargo build --quiet
readonly BOTS=target/debug/etappe1-bots
failed=()

"$BOTS" combat --pumpkin "$PUMPKIN" --run-dir run/combat || failed+=(combat)
"$BOTS" load --pumpkin "$PUMPKIN" --seconds "$LOAD_SECONDS" --run-dir run/load || failed+=(load)

"$PORTAL_SCRIPTS/start.sh"
trap '"$PORTAL_SCRIPTS/stop.sh"' EXIT
"$BOTS" portal --rounds "$ROUNDS" --run-dir run/portal || failed+=(portal)

if ((${#failed[@]})); then
    echo "failed: ${failed[*]}"
    exit 1
fi
echo "all scenarios passed"
