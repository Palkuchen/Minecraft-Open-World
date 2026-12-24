#!/usr/bin/env bash
# Builds the bots and runs every scenario once. Fails if one of them fails.
# usage: PUMPKIN=/path/to/pumpkin run_all.sh
set -euo pipefail

cd "$(dirname "$0")"
readonly PORTAL_SCRIPTS=../portal/scripts ENEMY_PLUGIN=../enemy/plugin COMBAT_PLUGIN=../../etappe3/plugin
readonly PUMPKIN=${PUMPKIN:?set PUMPKIN to the path of the Pumpkin binary}
readonly ROUNDS=${ROUNDS:-10} LOAD_SECONDS=${LOAD_SECONDS:-60}

cargo build --quiet
(cd "$ENEMY_PLUGIN" && cargo build --quiet --release)
(cd "$COMBAT_PLUGIN" && cargo build --quiet --release)
readonly BOTS=target/debug/etappe1-bots
failed=()

"$BOTS" combat --pumpkin "$PUMPKIN" --run-dir run/combat || failed+=(combat)
"$BOTS" load --pumpkin "$PUMPKIN" --seconds "$LOAD_SECONDS" --run-dir run/load || failed+=(load)
"$BOTS" enemy --pumpkin "$PUMPKIN" --rounds "$ROUNDS" --run-dir run/enemy \
    --plugin "$ENEMY_PLUGIN/target/wasm32-wasip3/release/enemy_plugin.wasm" || failed+=(enemy)
"$BOTS" duel --pumpkin "$PUMPKIN" --rounds "$ROUNDS" --run-dir run/duel || failed+=(duel)
"$BOTS" foes --pumpkin "$PUMPKIN" --rounds "$ROUNDS" --run-dir run/foes || failed+=(foes)
"$BOTS" weapons --pumpkin "$PUMPKIN" --rounds "$ROUNDS" --run-dir run/weapons || failed+=(weapons)
"$BOTS" boss --pumpkin "$PUMPKIN" --run-dir run/boss || failed+=(boss)
"$BOTS" room --pumpkin "$PUMPKIN" --run-dir run/room || failed+=(room)
<<<<<<< HEAD
"$BOTS" access --pumpkin "$PUMPKIN" --run-dir run/access || failed+=(access)
=======
"$BOTS" remains --pumpkin "$PUMPKIN" --rounds "$ROUNDS" --run-dir run/remains || failed+=(remains)
>>>>>>> origin/main

"$PORTAL_SCRIPTS/start.sh"
trap '"$PORTAL_SCRIPTS/stop.sh"' EXIT
"$BOTS" portal --rounds "$ROUNDS" --run-dir run/portal || failed+=(portal)

if ((${#failed[@]})); then
    echo "failed: ${failed[*]}"
    exit 1
fi
echo "all scenarios passed"
