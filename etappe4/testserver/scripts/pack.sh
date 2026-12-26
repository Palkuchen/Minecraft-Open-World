#!/usr/bin/env bash
# Packs everything testserver.sh needs, so that the target computer neither builds nor needs Git.
# usage: pack.sh OUTPUT.tar.gz
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"

: "${1:?usage: pack.sh OUTPUT.tar.gz}"
OUTPUT="$(realpath "$1")"
readonly OUTPUT
readonly NAME=daemmerweit-linux
readonly WASM=target/wasm32-wasip3/release
readonly FILES=(
    etappe1/portal/scripts/common.sh
    etappe1/portal/versions.env
    etappe2/scripts/common.sh
    etappe2/scripts/lifecycle.sh
    "etappe2/level-plugin/$WASM/level_plugin.wasm"
    "etappe3/plugin/$WASM/combat_plugin.wasm"
    etappe4/testserver/config
    etappe4/testserver/scripts/common.sh
    etappe4/testserver/scripts/guests.sh
    etappe4/testserver/scripts/service.sh
    etappe4/testserver/scripts/watchdog.sh
    etappe4/testserver/testserver.sh
    target/release/keeper
)

staging="$(mktemp -d)"
trap 'rm -rf "${staging:?}"' EXIT
package="$staging/$NAME"
mkdir -p "$package/tools/pumpkin/target/release"
(cd "$REPO_DIR" && cp -r --parents "${FILES[@]}" "$package")
cp "$PUMPKIN_DIR/target/release/pumpkin" "$package/tools/pumpkin/target/release/"
cp "$TOOLS_DIR/$VELOCITY_JAR" "$package/tools/"
cp -r "$WORLDS_DIR" "$package/worlds"
cat > "$package/testserver.sh" <<'LAUNCHER'
#!/usr/bin/env bash
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
export TOOLS_DIR="$here/tools" WORLDS_DIR="$here/worlds" RUNTIME_DIR="$here/daten"
exec "$here/etappe4/testserver/testserver.sh" "$@"
LAUNCHER
chmod +x "$package/testserver.sh"
tar --owner=0 --group=0 -czf "$OUTPUT" -C "$staging" "$NAME"
echo "$OUTPUT"
