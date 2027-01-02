#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
model="${1:?usage: linux-local.sh ggml-tiny.bin speech.wav [SCREENSHOT_DIR]}"
speech="${2:?usage: linux-local.sh ggml-tiny.bin speech.wav [SCREENSHOT_DIR]}"
for tool in xvfb-run pulseaudio pactl paplay unshare; do
    command -v "$tool" >/dev/null || { echo "$tool is not installed"; exit 1; }
done
cargo test --release --locked --test linux_local --no-run
export WISPX_PRIVATE_DISPLAY=1
export WISPX_TEST_MODEL="$(realpath "$model")"
export WISPX_TEST_SPEECH="$(realpath "$speech")"
if [[ -n "${3:-}" ]]; then
    export WISPX_TEST_SHOTS="$(realpath -m "$3")"
fi
unset WAYLAND_DISPLAY DBUS_SESSION_BUS_ADDRESS
exec unshare --map-current-user --net timeout 110 \
    xvfb-run -a -s "-screen 0 1100x800x24" \
    cargo test --release --offline --locked --test linux_local -- --ignored --nocapture --test-threads=1 \
    --skip a_new_install_downloads_its_first_model
