# ESP32 clock


![ESP32 clock](/assets/photo.jpg)

A Rust clock for the original Xtensa ESP32 and an HT16K33 four-digit display.
Wi-Fi provides NTP time synchronization and public-IP geolocation for the UTC
offset and twilight-based brightness. The display shows `--:--` until both time
and location are available.

## ESP32 toolchain

These instructions assume Rust, rustup, a stable toolchain, and zsh are already
installed.

The original ESP32 needs an Xtensa-capable compiler and linker. Install them
with `espup`, and install `espflash` to upload firmware:

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cargo +stable install espup --locked
cargo +stable install espflash --locked
espup install
source "$HOME/export-esp.sh"
```

Keep `~/.cargo/bin` on your shell's PATH. With the default espup installation,
`~/export-esp.sh` sets the ESP linker PATH and LLVM library location. Source it
in terminals used for manual builds; [flash-wifi.zsh](flash-wifi.zsh) sources
it automatically and expects it at that location.

The project selects `xtensa-esp32-none-elf` in
[.cargo/config.toml](.cargo/config.toml). Use `cargo +esp` for firmware commands.
The chip configuration is for the original ESP32, not C3, C6, S2, or S3.

See the [Espressif toolchain guide](https://docs.espressif.com/projects/rust/book/getting-started/toolchain.html)
for other platforms and installation details.

## Serial-port access

Plug in the ESP32 with a USB data cable. On Linux, find its serial port:

```sh
find /dev -maxdepth 1 \( -name 'ttyUSB*' -o -name 'ttyACM*' \) -print
ls -l /dev/ttyUSB0
```

Use your actual port in place of `/dev/ttyUSB0`. A stable device path under
`/dev/serial/by-id/` also works.

If the port belongs to `uucp` (common on Arch Linux), grant your account access:

```sh
sudo -A usermod -aG uucp "$(id -un)"
```

Use the device's actual owning group; other distributions may use `dialout`.
Log out of your desktop session and back in so applications inherit the new
membership, or run `newgrp uucp` for immediate access in a new shell.
Run the flashing script as your normal user, not root.

## Build and flash

From the repository root, fetch dependencies once before using the offline
flashing script:

```sh
source "$HOME/export-esp.sh"
cargo +esp fetch --locked
```

Repeat the fetch after dependency changes as needed. The script builds with
`--release --locked --offline`, using the project's lockfile and cached packages.

The script is tracked without its executable bit, so invoke it with zsh:

```sh
zsh flash-wifi.zsh /dev/ttyUSB0
```

Always pass the serial port explicitly on Linux; the script's default is the
macOS path `/dev/cu.usbserial-0001`.

Enter your secured **2.4 GHz** Wi-Fi network name and password when prompted.
Password input is hidden. The script:

1. Loads the ESP toolchain environment from `~/export-esp.sh`.
2. Builds firmware with the supplied Wi-Fi credentials in a private temporary
   directory.
3. Flashes the ESP32 and opens a serial monitor after successful flashing.
4. Removes the temporary build directory on exit.

Each invocation rebuilds the firmware. To change Wi-Fi networks, run it again.

Arguments after the port are forwarded to `espflash`. For example, to use the
ROM bootloader without a flash stub at 115200 baud:

```sh
zsh flash-wifi.zsh /dev/ttyUSB0 --no-stub --baud 115200
```

**Wi-Fi credentials remain embedded in the firmware on the device.** Hidden
input and temporary-file cleanup do not encrypt them. Do not share configured
firmware or build artifacts.
