# Build MatCraft and install it with its font library and user guide into %LOCALAPPDATA%\Programs\MatCraft.
# Close MatCraft first. Run from this folder:  powershell -ExecutionPolicy Bypass -File install-windows.ps1
$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot
if (Get-Process matcraft -ErrorAction SilentlyContinue) { throw "MatCraft is running: close it first." }
cargo build --release
if ($LASTEXITCODE -ne 0) { throw "Build failed." }
$dir = Join-Path $env:LOCALAPPDATA "Programs\MatCraft"
New-Item -ItemType Directory -Force $dir | Out-Null
Copy-Item target\release\matcraft.exe (Join-Path $dir "matcraft.exe") -Force
$lib = Join-Path $PSScriptRoot "fonts\library"
if (Test-Path $lib) {
    # fonts plus each family's licence and description; skip the git data
    robocopy $lib (Join-Path $dir "fonts") *.ttf *.otf *.txt METADATA.pb /MIR /XD .git /NFL /NDL /NJH /NJS /NP | Out-Null
    if ($LASTEXITCODE -ge 8) { throw "Copying the font library failed (robocopy $LASTEXITCODE)." }
} else {
    "No font library found: run fetch-fonts.ps1 first to ship the fonts."
}
# the user guide, opened by the Help button
if (Get-Command python -ErrorAction SilentlyContinue) { python docs\build-html.py }
robocopy docs (Join-Path $dir "help") user-guide.html /NFL /NDL /NJH /NJS /NP | Out-Null
robocopy docs\images (Join-Path $dir "help\images") *.png /MIR /NFL /NDL /NJH /NJS /NP | Out-Null
if ($LASTEXITCODE -ge 8) { throw "Copying the user guide failed (robocopy $LASTEXITCODE)." }
"Installed to $dir"
