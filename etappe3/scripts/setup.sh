#!/usr/bin/env bash
# Builds Pumpkin and the combat plugin. The first run takes long, later runs only build changes.
source "$(dirname "${BASH_SOURCE[0]}")/../../etappe1/portal/scripts/common.sh"

mkdir -p "$TOOLS_DIR"
fetch_pumpkin
rustup target add wasm32-wasip3
(cd "$PUMPKIN_DIR" && cargo build --release --bin pumpkin)
(cd "$REPO_DIR/etappe3/plugin" && cargo build --release)
