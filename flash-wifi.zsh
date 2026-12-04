#!/bin/zsh
set -eu
umask 077

cd -- "${0:A:h}"
source ~/export-esp.sh

read -r 'CLOCK_WIFI_SSID?2.4 GHz Wi-Fi name: '
read -rs 'CLOCK_WIFI_PASSWORD?Wi-Fi password: '
print
if [[ -z "$CLOCK_WIFI_SSID" || -z "$CLOCK_WIFI_PASSWORD" ]]; then
    print -u2 'Enter the name and password of your secured Wi-Fi network.'
    exit 1
fi

# Keep build artifacts containing credentials in a private directory and remove them on exit.
build_dir=$(mktemp -d "${TMPDIR:-/tmp}/esp32-clock.XXXXXXXX")
trap 'rm -rf -- "$build_dir"' EXIT
CARGO_TARGET_DIR="$build_dir" \
    CLOCK_WIFI_SSID="$CLOCK_WIFI_SSID" CLOCK_WIFI_PASSWORD="$CLOCK_WIFI_PASSWORD" \
    cargo +esp build --release --locked --offline
unset CLOCK_WIFI_SSID CLOCK_WIFI_PASSWORD

# Arguments after the serial port are passed through to espflash.
espflash flash --skip-update-check --chip esp32 --port "${1:-/dev/cu.usbserial-0001}" "${@:2}" \
    --monitor "$build_dir/xtensa-esp32-none-elf/release/esp32-clock"
