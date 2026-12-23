#!/usr/bin/env bash
set -euo pipefail

PORTAL_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
REPO_DIR="$(cd "$PORTAL_DIR/../.." && pwd)"
RUNTIME_DIR="${RUNTIME_DIR:-$REPO_DIR/.runtime}"
TOOLS_DIR="${TOOLS_DIR:-$RUNTIME_DIR/tools}"
PUMPKIN_DIR="${PUMPKIN_DIR:-$TOOLS_DIR/pumpkin}"

PROXY_PORT=25565
LEVEL_A_PORT=25601
LEVEL_B_PORT=25602
HANDOVER_PORT=25610

source "$PORTAL_DIR/versions.env"

is_open() {
    (exec 3<>"/dev/tcp/127.0.0.1/$1") 2>/dev/null
}
