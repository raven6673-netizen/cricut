# Build the Linux version of Kerf on Windows (no Linux machine needed), with Zig as the linker.
# The program needs glibc 2.34 or newer (Fedora 35+, Bazzite, Ubuntu 22.04+) and loads its
# graphics libraries (Wayland or X11, EGL/OpenGL) from the computer at start-up.
# Result: target\x86_64-unknown-linux-gnu\release\kerf, which install-linux.sh picks up.
# Run from this folder:  powershell -ExecutionPolicy Bypass -File build-linux.ps1
$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot
rustup target add x86_64-unknown-linux-gnu | Out-Null
if (-not (Get-Command cargo-zigbuild -ErrorAction SilentlyContinue)) { cargo install cargo-zigbuild }
if (-not (Get-Command zig -ErrorAction SilentlyContinue)) {
    # Zig from PyPI (the ziglang package); cargo-zigbuild finds it on PATH
    python -m pip install --user --quiet ziglang
    $zig = python -c "import ziglang, os; print(os.path.dirname(ziglang.__file__))"
    $env:PATH = "$zig;$env:PATH"
}
cargo zigbuild --release --target x86_64-unknown-linux-gnu.2.34
if ($LASTEXITCODE -ne 0) { throw "Build failed." }
# the unit tests as one Linux program too (kerf-tests), so they can run on a Linux box without Rust
$out = "target\x86_64-unknown-linux-gnu\release"
$json = cargo zigbuild --release --tests --target x86_64-unknown-linux-gnu.2.34 --message-format=json-render-diagnostics
if ($LASTEXITCODE -ne 0) { throw "Building the tests failed." }
$tests = $json | ForEach-Object { try { $_ | ConvertFrom-Json } catch {} } |
    Where-Object { $_.reason -eq "compiler-artifact" -and $_.profile.test -and $_.executable } |
    Select-Object -Last 1 -ExpandProperty executable
Copy-Item $tests (Join-Path $out "kerf-tests") -Force
"Linux build ready: $out\kerf (install it on Linux with install-linux.sh) and $out\kerf-tests (the unit tests)"
