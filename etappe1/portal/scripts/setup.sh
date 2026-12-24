#!/usr/bin/env bash
# Builds Pumpkin, the handover service and the gate plugin, and downloads Velocity.
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"

mkdir -p "$TOOLS_DIR"

if [[ ! -d "$PUMPKIN_DIR" ]]; then
    git init --quiet "$PUMPKIN_DIR"
    git -C "$PUMPKIN_DIR" remote add origin https://github.com/Pumpkin-MC/Pumpkin
fi
if [[ "$(git -C "$PUMPKIN_DIR" rev-parse HEAD 2>/dev/null)" != "$PUMPKIN_COMMIT" ]]; then
    git -C "$PUMPKIN_DIR" fetch --quiet --depth 1 origin "$PUMPKIN_COMMIT"
    git -C "$PUMPKIN_DIR" checkout --quiet "$PUMPKIN_COMMIT"
fi

if [[ ! -f "$TOOLS_DIR/$VELOCITY_JAR" ]]; then
    curl -sSfL -o "$TOOLS_DIR/$VELOCITY_JAR" \
        "https://fill-data.papermc.io/v1/objects/$VELOCITY_SHA256/$VELOCITY_JAR"
fi
echo "$VELOCITY_SHA256  $TOOLS_DIR/$VELOCITY_JAR" | sha256sum --check --quiet

rustup target add wasm32-wasip3
(cd "$PUMPKIN_DIR" && cargo build --release --bin pumpkin)
(cd "$REPO_DIR" && cargo build --release -p handover)
(cd "$PORTAL_DIR/gate-plugin" && cargo build --release)
