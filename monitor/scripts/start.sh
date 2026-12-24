#!/usr/bin/env bash
# Starts the monitor. It may run before, during and after the servers it watches.
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"

if is_running; then
    echo "The monitor is already running"
    exit
fi
mkdir -p "$RUNTIME_DIR/logs"
LOG="$RUNTIME_DIR/logs/monitor.log"
setsid nohup "$REPO_DIR/target/release/monitor" "$MONITOR_CONFIG" "$RUNTIME_DIR" \
    > "$LOG" 2>&1 < /dev/null &
echo $! > "$PID_FILE"
until grep -q '^the page is on' "$LOG"; do
    is_running || { cat "$LOG" >&2; rm "$PID_FILE"; exit 1; }
    sleep 0.1
done
cat "$LOG"
