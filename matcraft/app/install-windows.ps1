# Build MatCraft and install it with its font library into %LOCALAPPDATA%\Programs\MatCraft.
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
"Installed to $dir"
