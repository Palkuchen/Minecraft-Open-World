#!/usr/bin/env bash
# Stops what start.sh started. With --reset it also deletes the test worlds and figures.
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"

STOP_TIMEOUT_SECONDS=20

for name in proxy level-a level-b handover; do
    pid_file="$RUNTIME_DIR/$name.pid"
    [[ -f "$pid_file" ]] || continue
    pid="$(cat "$pid_file")"
    kill "$pid" 2>/dev/null || true
    deadline=$((SECONDS + STOP_TIMEOUT_SECONDS))
    while kill -0 "$pid" 2>/dev/null; do
        if ((SECONDS > deadline)); then
            echo "$name does not stop, killing it" >&2
            kill -9 "$pid"
            break
        fi
        sleep 0.1
    done
    rm -f "$pid_file" "$(console_of "$name")"
done

if [[ "${1:-}" == "--reset" ]]; then
    rm -rf "$RUNTIME_DIR"/{level-a,level-b,figures}
fi
