# Build Kerf and install it with its font library and user guide into %LOCALAPPDATA%\Programs\Kerf.
# Close Kerf first. Run from this folder:  powershell -ExecutionPolicy Bypass -File install-windows.ps1
$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot
if (Get-Process kerf, matcraft -ErrorAction SilentlyContinue) { throw "Kerf (or the old MatCraft) is running: close it first." }
cargo build --release
if ($LASTEXITCODE -ne 0) { throw "Build failed." }
$dir = Join-Path $env:LOCALAPPDATA "Programs\Kerf"
New-Item -ItemType Directory -Force $dir | Out-Null
Copy-Item target\release\kerf.exe (Join-Path $dir "kerf.exe") -Force
Copy-Item assets\kerf.ico (Join-Path $dir "kerf.ico") -Force
# Kerf was called MatCraft: move the font library from the old install instead of copying 2 GB again
$old = Join-Path $env:LOCALAPPDATA "Programs\MatCraft"
if ((Test-Path (Join-Path $old "fonts")) -and -not (Test-Path (Join-Path $dir "fonts"))) {
    Move-Item (Join-Path $old "fonts") (Join-Path $dir "fonts")
}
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
# shortcuts on the desktop and in the Start menu, with the Kerf logo
$shell = New-Object -ComObject WScript.Shell
foreach ($folder in @([Environment]::GetFolderPath("Desktop"), [Environment]::GetFolderPath("Programs"))) {
    $lnk = $shell.CreateShortcut((Join-Path $folder "Kerf.lnk"))
    $lnk.TargetPath = Join-Path $dir "kerf.exe"
    $lnk.WorkingDirectory = $dir
    $lnk.IconLocation = (Join-Path $dir "kerf.ico") + ",0"
    $lnk.Description = "Kerf: design and cut on a Cricut Maker"
    $lnk.Save()
}
"Installed to $dir, with shortcuts on the desktop and in the Start menu"
