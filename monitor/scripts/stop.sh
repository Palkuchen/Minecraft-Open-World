#!/usr/bin/env bash
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"

if is_running; then
    kill "$(cat "$PID_FILE")"
fi
rm -f "$PID_FILE"
