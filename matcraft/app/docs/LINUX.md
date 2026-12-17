# Kerf on Linux (Bazzite)

How to build Kerf for Linux, install it, and check it works. For using Kerf, see the [user guide](USER-GUIDE.md).

## What the Linux build needs

- **To run:** glibc 2.34 or newer (Fedora 35+, Bazzite, Ubuntu 22.04+). Kerf links only `libc` and `libm`; the window libraries (Wayland or X11, `libxkbcommon`, EGL/OpenGL, and `libdbus` for the file dialogs) are loaded when it starts. Every desktop Linux, Bazzite included, already has them. It runs on Wayland and X11.
- **USB cable:** the Maker is a USB serial device (vendor `20d3`), which Linux shows as `/dev/ttyACM0`. Kerf finds it by reading `/sys/class/tty`, so no udev library is needed. Your account needs permission to open it: install `assets/70-kerf.rules` (the installer prints the command). The rule gives the signed-in user access (`uaccess`) and tells ModemManager to leave the port alone.
- **Where things go:** settings in `~/.config/kerf` (`$XDG_CONFIG_HOME/kerf`), projects in `~/Documents/Kerf`, the program, font library and user guide in `~/.local/share/kerf`. Kerf looks for `fonts` and `help` next to the program and in `~/.local/share/kerf`.

## Building

### On Windows (cross-compile)

No Linux machine needed. From `matcraft/app` in PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -File .\build-linux.ps1
```

It installs [cargo-zigbuild](https://github.com/rust-cross/cargo-zigbuild) and Zig (from PyPI) the first time, then builds `target/x86_64-unknown-linux-gnu/release/kerf` and `kerf-tests` (the unit tests as one Linux program). `install-linux.sh` picks up `kerf` from there.

### On Bazzite (in a toolbox)

Bazzite's system is read-only, so build inside a toolbox (a Fedora container that shares your home folder):

```bash
toolbox create kerf-build
toolbox enter kerf-build
sudo dnf install -y gcc git
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source ~/.cargo/env
cd <the cricut clone>/matcraft/app
cargo build --release
cargo test --release
exit
```

`install-linux.sh` uses `target/release/kerf` when it is newer than a Windows-built one. Run the installer and Kerf itself from a normal terminal (outside the toolbox).

## Installing

From `matcraft/app` on the Linux PC:

```bash
bash fetch-fonts.sh       # only if fonts/library isn't there yet (2.3 GB)
bash install-linux.sh
```

Set `KERF_BIN=/path/to/kerf` to install a particular build, or `KERF_FONTS=/path/to/fonts` to copy the font library from another folder (for example the `fonts` folder of the Windows install). Then run the `sudo` command it prints, once, and replug the USB cable.

## Checking it works

- **Unit tests:** `cargo test --release` (in the toolbox), or without Rust: `./target/x86_64-unknown-linux-gnu/release/kerf-tests` from a Windows build. All should pass; one font-library test is skipped unless asked for.
- **Self-test:** `KERF_SELFTEST_DIR=/tmp/kerf-selftest kerf --feature selftest` opens Kerf, runs about 110 checks and prints PASS/FAIL for each in the terminal (also saved to `selftest.txt` in that folder). Close the window when it is done. The font checks need the font library installed.
- **Machine:** copy `machine.json` (it holds the encryption key) from Kerf's Windows settings folder (`%APPDATA%\kerf`, or `%APPDATA%\matcraft`) into `~/.config/kerf/`. Plug in and turn on the Maker, start Kerf, open **Machine**, choose **USB cable**, click **Test USB**, then **Connect**, then under **Commands** try **Home the blade turn** and **Wake / flush**.

## If something goes wrong

- `ls -l /dev/ttyACM*` shows the port; `udevadm info /dev/ttyACM0 | grep -E 'ID_VENDOR_ID|ID_MM'` shows whether the rule matched (`ID_MM_DEVICE_IGNORE=1`). `getfacl /dev/ttyACM0` should list your user.
- "Permission denied" when connecting: the rule isn't installed, or the cable wasn't replugged after installing it.
- The window doesn't open: run `kerf` in a terminal and read the error. `env -u WAYLAND_DISPLAY kerf` tries X11 (XWayland) instead of Wayland.
