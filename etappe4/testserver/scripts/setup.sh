#!/usr/bin/env bash
# Builds everything the server needs. Pumpkin alone takes long, later runs only build changes.
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"

"$REPO_DIR/etappe2/scripts/setup.sh"
(cd "$REPO_DIR/etappe3/plugin" && cargo build --release)
"$TESTSERVER_DIR/scripts/worlds.sh"
