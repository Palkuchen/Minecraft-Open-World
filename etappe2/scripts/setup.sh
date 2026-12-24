#!/usr/bin/env bash
# Builds the keeper and the level plugin. Pumpkin and Velocity come from the setup of etappe1.
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"

if ! has_pinned_pumpkin || [[ ! -x "$PUMPKIN_DIR/target/release/pumpkin" || ! -f "$TOOLS_DIR/$VELOCITY_JAR" ]]; then
    TOOLS_DIR="$TOOLS_DIR" "$PORTAL_DIR/scripts/setup.sh"
fi
rustup target add wasm32-wasip3
(cd "$REPO_DIR" && cargo build --release -p keeper)
(cd "$STAGE_DIR/level-plugin" && cargo build --release)
