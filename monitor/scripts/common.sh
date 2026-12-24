#!/usr/bin/env bash
set -euo pipefail

MONITOR_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
REPO_DIR="$(cd "$MONITOR_DIR/.." && pwd)"
RUNTIME_DIR="${RUNTIME_DIR:-$REPO_DIR/.runtime/etappe2}"
MONITOR_CONFIG="${MONITOR_CONFIG:-$MONITOR_DIR/config.toml}"
PID_FILE="$RUNTIME_DIR/monitor.pid"

is_running() {
    [[ -f "$PID_FILE" ]] && kill -0 "$(cat "$PID_FILE")" 2>/dev/null
}
