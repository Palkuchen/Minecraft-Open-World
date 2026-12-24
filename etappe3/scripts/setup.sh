#!/usr/bin/env bash
# Builds Pumpkin and the combat plugin. The first run takes long, later runs only build changes.
source "$(dirname "${BASH_SOURCE[0]}")/../../etappe1/portal/scripts/common.sh"

mkdir -p "$TOOLS_DIR"
if [[ ! -d "$PUMPKIN_DIR" ]]; then
    git clone --depth 1 --branch "$PUMPKIN_TAG" https://github.com/Pumpkin-MC/Pumpkin "$PUMPKIN_DIR"
fi
if [[ "$(git -C "$PUMPKIN_DIR" rev-parse HEAD)" != "$PUMPKIN_COMMIT" ]]; then
    echo "Pumpkin in $PUMPKIN_DIR is not at $PUMPKIN_COMMIT" >&2
    exit 1
fi
rustup target add wasm32-wasip3
(cd "$PUMPKIN_DIR" && cargo build --release --bin pumpkin)
(cd "$REPO_DIR/etappe3/plugin" && cargo build --release)
