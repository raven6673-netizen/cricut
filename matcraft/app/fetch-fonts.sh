#!/usr/bin/env bash
# Download the font library Kerf ships with: the Google Fonts collection (ofl, apache and ufl
# folders; every family keeps its licence file). About 1 GB; only the fonts, no history.
# Run from this folder:  bash fetch-fonts.sh   (then install-linux.sh copies it into place)
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")"
dest=fonts/library
if [ -d "$dest/.git" ]; then
    git -C "$dest" pull --depth 1
else
    git clone --depth 1 --filter=blob:none --sparse https://github.com/google/fonts "$dest"
    git -C "$dest" sparse-checkout init --cone
    git -C "$dest" sparse-checkout set ofl apache ufl
fi
n=$(find "$dest" -name .git -prune -o -type f \( -name '*.ttf' -o -name '*.otf' \) -print | wc -l)
echo "Font library ready: $n font files in $dest"
