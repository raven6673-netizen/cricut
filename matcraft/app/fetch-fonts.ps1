# Download the font library MatCraft ships with: the Google Fonts collection (ofl, apache and ufl
# folders; every family keeps its licence file). About 1 GB; only the fonts, no history.
# Run from this folder:  powershell -ExecutionPolicy Bypass -File fetch-fonts.ps1
$ErrorActionPreference = "Stop"
$dest = Join-Path $PSScriptRoot "fonts\library"
if (Test-Path (Join-Path $dest ".git")) {
    git -C $dest pull --depth 1
} else {
    git clone --depth 1 --filter=blob:none --sparse https://github.com/google/fonts $dest
    git -C $dest sparse-checkout init --cone
    git -C $dest sparse-checkout set ofl apache ufl
}
$n = (Get-ChildItem $dest -Recurse -Include *.ttf, *.otf | Measure-Object).Count
"Font library ready: $n font files in $dest"
