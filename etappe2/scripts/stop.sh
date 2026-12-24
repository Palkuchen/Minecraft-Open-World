#!/usr/bin/env bash
# Stops what start.sh started. With --reset it also deletes the test worlds and all figures.
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"

for name in proxy level-a level-b keeper; do
    "$STAGE_DIR/scripts/service.sh" stop "$name"
done
if [[ "${1:-}" == "--reset" ]]; then
    rm -rf "$RUNTIME_DIR"/{level-a,level-b,logs} "$RUNTIME_DIR"/figures.db*
fi
