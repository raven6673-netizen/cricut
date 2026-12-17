#!/usr/bin/env bash
# Install Kerf for this Linux user, with its font library and user guide:
#   program, fonts and help  ~/.local/share/kerf
#   command                  ~/.local/bin/kerf (a link to the program)
#   app menu entry and icon  ~/.local/share/applications, ~/.local/share/icons
# Close Kerf first. Run from this folder:  bash install-linux.sh
# Nothing here needs sudo. The USB rule does: the script prints that command for you to run.
#
# The program it installs, newest first:
#   $KERF_BIN if set
#   target/release/kerf                          (built on Linux: cargo build --release)
#   target/x86_64-unknown-linux-gnu/release/kerf (built on Windows: build-linux.ps1)
# If neither exists and cargo is available, it builds one.
# Fonts come from fonts/library (fetch-fonts.sh), or from $KERF_FONTS if set (any folder of fonts,
# for example the fonts folder of the Windows install).
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"

if pgrep -x kerf >/dev/null 2>&1; then
    echo "Kerf is running: close it first." >&2
    exit 1
fi

# ---- the program
bin="${KERF_BIN:-}"
if [ -z "$bin" ]; then
    for c in target/release/kerf target/x86_64-unknown-linux-gnu/release/kerf; do
        if [ -f "$c" ] && { [ -z "$bin" ] || [ "$c" -nt "$bin" ]; }; then bin="$c"; fi
    done
fi
if [ -z "$bin" ]; then
    if command -v cargo >/dev/null 2>&1; then
        cargo build --release
        bin=target/release/kerf
    else
        echo "No Kerf program found and no Rust here to build one." >&2
        echo "Build it first (see docs/LINUX.md), or set KERF_BIN=/path/to/kerf." >&2
        exit 1
    fi
fi
echo "Installing $bin"

share="${XDG_DATA_HOME:-$HOME/.local/share}"
dir="$share/kerf"
mkdir -p "$dir" "$HOME/.local/bin" "$share/applications" "$share/icons/hicolor/256x256/apps"
install -m 755 "$bin" "$dir/kerf"
ln -sfn "$dir/kerf" "$HOME/.local/bin/kerf"

# ---- the font library: fonts plus each family's licence and description, no git data
lib="${KERF_FONTS:-fonts/library}"
if [ -d "$lib" ]; then
    echo "Copying the font library from $lib (about 2 GB the first time)..."
    mkdir -p "$dir/fonts"
    if command -v rsync >/dev/null 2>&1; then
        rsync -a --delete --prune-empty-dirs --exclude .git --include '*/' \
            --include '*.ttf' --include '*.otf' --include '*.txt' --include METADATA.pb --exclude '*' \
            "$lib/" "$dir/fonts/"
    else
        (cd "$lib" && find . -name .git -prune -o -type f \
            \( -name '*.ttf' -o -name '*.otf' -o -name '*.txt' -o -name METADATA.pb \) -print0 \
            | tar --null -T - -cf -) | tar -C "$dir/fonts" -xf -
    fi
else
    echo "No font library found: run fetch-fonts.sh first to install the fonts (Kerf still works with the computer's own fonts)."
fi

# ---- the user guide, opened by the Help button
if command -v python3 >/dev/null 2>&1; then python3 docs/build-html.py >/dev/null || true; fi
mkdir -p "$dir/help/images"
cp -f docs/user-guide.html "$dir/help/"
cp -f docs/images/*.png "$dir/help/images/" 2>/dev/null || true

# ---- app menu entry and icon
cp -f assets/kerf-256.png "$share/icons/hicolor/256x256/apps/kerf.png"
cat > "$share/applications/Kerf.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Kerf
GenericName=Cutting machine studio
Comment=Design and cut on a Cricut Maker
Exec=$dir/kerf
Icon=kerf
Terminal=false
Categories=Graphics;Utility;
StartupWMClass=Kerf
EOF
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database -q "$share/applications" || true
command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -q -t "$share/icons/hicolor" || true

# ---- USB permission rule (needs sudo, so only printed)
cp -f assets/70-kerf.rules "$dir/70-kerf.rules"
echo
echo "Installed to $dir (command: kerf, and Kerf in the app menu)."
case ":$PATH:" in *":$HOME/.local/bin:"*) ;; *) echo "Note: ~/.local/bin isn't on your PATH; start Kerf from the app menu or as $dir/kerf." ;; esac
if cmp -s assets/70-kerf.rules /etc/udev/rules.d/70-kerf.rules; then
    echo "The USB rule is already installed."
else
    echo
    echo "One more step for the USB cable: let your account use the machine's port. Run this once:"
    echo
    echo "  sudo cp $dir/70-kerf.rules /etc/udev/rules.d/ && sudo udevadm control --reload && sudo udevadm trigger"
    echo
    echo "then unplug the machine's USB cable and plug it back in."
fi
