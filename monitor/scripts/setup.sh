#!/usr/bin/env bash
# Builds the monitor and its plugin. The levels load the plugin at their next start.
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"

rustup target add wasm32-wasip3
(cd "$REPO_DIR" && cargo build --release -p monitor)
(cd "$MONITOR_DIR/plugin" && cargo build --release)
