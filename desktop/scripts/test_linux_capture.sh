#!/bin/sh
# Runs the tests of the key capture that need a display: on X11 under Xvfb, and on Wayland in a
# Sway without a screen. Needs the programs xvfb-run, xauth and sway.
set -eu

cd "$(dirname "$0")/.."

# Built first, so that the limit below is for the tests alone. They need seconds: one that waits for
# an event which never comes fails then, and does not hang.
cargo test --package openatk-desktop --no-run
export TIME_LIMIT=60

# These replace the arguments that xvfb-run passes by itself. Without -noreset the server starts
# over when its last program leaves, which happens between two tests.
xvfb-run --auto-servernum --server-args "-screen 0 1280x800x24 -nolisten tcp -noreset" \
  timeout "$TIME_LIMIT" \
  cargo test --package openatk-desktop -- --ignored --test-threads=1 key_capture::x11

# Sway puts its sockets here, apart from those of a running desktop.
XDG_RUNTIME_DIR=$(mktemp -d)
export XDG_RUNTIME_DIR
trap 'rm -rf "$XDG_RUNTIME_DIR"' EXIT

# Sway starts the tests once it is ready, and ends with them.
cat > "$XDG_RUNTIME_DIR/tests.sh" <<'TESTS'
timeout "$TIME_LIMIT" \
  cargo test --package openatk-desktop -- --ignored --test-threads=1 key_capture::wayland
echo $? > "$XDG_RUNTIME_DIR/status"
swaymsg exit
TESTS

cat > "$XDG_RUNTIME_DIR/sway.conf" <<'CONFIG'
xwayland disable
output HEADLESS-1 resolution 1280x800
bindsym Mod4+k nop k
bindsym Mod4+l nop l
exec sh "$XDG_RUNTIME_DIR/tests.sh"
CONFIG

WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1 \
  sway --config "$XDG_RUNTIME_DIR/sway.conf"

exit "$(cat "$XDG_RUNTIME_DIR/status")"
