#!/usr/bin/env bash
# Starts a flat evening world for trying out the combat with a normal client. Ctrl+C stops it.
# usage: probe.sh PLAYER_NAME [--fresh]
source "$(dirname "${BASH_SOURCE[0]}")/world.sh"

readonly PLAYER="${1:?usage: probe.sh PLAYER_NAME [--fresh]}"
readonly PORT="${PORT:-25565}"
readonly WORLD_DIR="$RUNTIME_DIR/combat-probe"
readonly START_TIMEOUT_SECONDS=60

if [[ ! "$PLAYER" =~ ^[A-Za-z0-9_]{1,16}$ ]]; then
    echo "$PLAYER is not a Minecraft name" >&2
    exit 1
fi
require_programs
require_free_port "$PORT"

[[ "${2:-}" == "--fresh" ]] && rm -rf "$WORLD_DIR"
prepare_world "$WORLD_DIR"
sed "s|@PORT@|$PORT|" "$REPO_DIR/etappe3/config/pumpkin.toml" > "$WORLD_DIR/pumpkin.toml"

cd "$WORLD_DIR"
coproc SERVER { exec "$PUMPKIN" > server.log 2>&1; }
readonly SERVER_ID=$SERVER_PID
exec {console}>&"${SERVER[1]}"
stop() {
    echo stop >&"$console" 2>/dev/null || true
    wait "$SERVER_ID" 2>/dev/null || true
}
trap 'exit 0' INT TERM
trap stop EXIT

deadline=$((SECONDS + START_TIMEOUT_SECONDS))
until is_open "$PORT"; do
    if ! kill -0 "$SERVER_ID" 2>/dev/null || ((SECONDS > deadline)); then
        echo "The server did not start, see $WORLD_DIR/server.log" >&2
        exit 1
    fi
    sleep 0.2
done
evening_rules >&"$console"
echo "op $PLAYER" >&"$console"
echo "Ready: join 127.0.0.1:$PORT as $PLAYER. Ctrl+C stops the server."
wait "$SERVER_ID"
