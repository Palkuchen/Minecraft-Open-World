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

# Commands written to this pipe reach the console of the level.
console_of() {
    echo "$RUNTIME_DIR/$1.console"
}

is_open() {
    (exec 3<>"/dev/tcp/127.0.0.1/$1") 2>/dev/null
}

# Velocity 4.4.1 needs Java 25.
find_java() {
    local candidate
    for candidate in "${JAVA:-}" /usr/lib/jvm/java-25*/bin/java "$(command -v java)"; do
        if [[ -x "$candidate" ]] && "$candidate" -version 2>&1 | grep -q 'version "\(2[5-9]\|[3-9][0-9]\)'; then
            echo "$candidate"
            return
        fi
    done
    echo "Java 25 or newer is missing (Ubuntu: apt install openjdk-25-jre-headless)" >&2
    return 1
}
