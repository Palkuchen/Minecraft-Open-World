#!/usr/bin/env bash
# Builds Pumpkin, the handover service and the gate plugin, and downloads Velocity.
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"

mkdir -p "$TOOLS_DIR"

if [[ ! -d "$PUMPKIN_DIR" ]]; then
    git clone --depth 1 --branch "$PUMPKIN_TAG" https://github.com/Pumpkin-MC/Pumpkin "$PUMPKIN_DIR"
fi
if [[ "$(git -C "$PUMPKIN_DIR" rev-parse HEAD)" != "$PUMPKIN_COMMIT" ]]; then
    echo "Pumpkin in $PUMPKIN_DIR is not at $PUMPKIN_COMMIT" >&2
    exit 1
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
