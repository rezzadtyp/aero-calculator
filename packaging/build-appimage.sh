#!/usr/bin/env bash
# Builds Calculator-x86_64.AppImage in the project root.
# Usage: packaging/build-appimage.sh [path/to/appimagetool]
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
tool="${1:-$(command -v appimagetool || true)}"
if [[ -z "$tool" ]]; then
    echo "appimagetool not found; pass its path as the first argument" >&2
    exit 1
fi

cd "$root"
cargo build --release

appdir="$root/target/AppDir"
rm -rf "$appdir"
mkdir -p "$appdir/usr/bin" "$appdir/usr/share/applications" "$appdir/usr/share/icons/hicolor/256x256/apps"

install -m755 target/release/calculator "$appdir/usr/bin/calculator"
strip "$appdir/usr/bin/calculator" || true
install -m644 packaging/calculator.desktop "$appdir/usr/share/applications/calculator-aero.desktop"
install -m644 packaging/calculator.png "$appdir/usr/share/icons/hicolor/256x256/apps/calculator-aero.png"

cp packaging/calculator.desktop "$appdir/calculator-aero.desktop"
cp packaging/calculator.png "$appdir/calculator-aero.png"
ln -sf calculator-aero.png "$appdir/.DirIcon"
cat > "$appdir/AppRun" <<'EOF'
#!/bin/sh
here="$(dirname "$(readlink -f "$0")")"
exec "$here/usr/bin/calculator" "$@"
EOF
chmod +x "$appdir/AppRun"

ARCH=x86_64 "$tool" --no-appstream "$appdir" "$root/Calculator-x86_64.AppImage"
