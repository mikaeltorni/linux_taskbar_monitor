#!/usr/bin/env bash
# Check that window rules install on Wayland, skip on X11 and report failures.
set -euo pipefail
cd "$(dirname "$0")/.."
SCRIPT_DIR="$PWD"
TARGET_HOME="$(mktemp -d)"
trap 'rm -rf "$TARGET_HOME"' EXIT
extension="$TARGET_HOME/.local/share/gnome-shell/extensions/app-rules@local"
marker="$TARGET_HOME/.config/taskbar-system-status-monitor/window-rules-skipped-x11"
enabled="$TARGET_HOME/enabled"

# msg TEXT - Print an installer message. Parameters: text. Returns: 0.
msg() { printf '%s\n' "$*"; }
# run_as_target COMMAND... - Run as the current user. Parameters: command. Returns: its status.
run_as_target() { "$@"; }
# enable_shell_extension ID - Record the enabled ID. Parameters: extension ID. Returns: 0.
enable_shell_extension() { printf '%s\n' "$1" >"$enabled"; }
# fail TEXT - Report a failed check. Parameters: reason. Returns: exits 1.
fail() { printf 'FAIL: %s\n' "$1" >&2; exit 1; }

source lib/rm_monitor_bin.sh
source lib/window_rules_extension.sh

SESSION_TYPE=x11 configure_window_rules_extension
[[ -f "$marker" && ! -e "$extension" ]] || fail "X11 must skip and leave a marker"
if SESSION_TYPE=tty configure_window_rules_extension; then fail "unknown session accepted"; fi

SESSION_TYPE=wayland configure_window_rules_extension
[[ ! -e "$marker" && "$(<"$enabled")" == app-rules@local ]] || fail "not enabled on Wayland"
cmp src/window_rules/extension.js "$extension/extension.js"
cmp src/window_rules/metadata.json "$extension/metadata.json"

rm -rf "$extension" "$enabled"
: >"$extension"
if SESSION_TYPE=wayland configure_window_rules_extension; then fail "write failure hidden"; fi
[[ ! -e "$enabled" ]] || fail "enabled after a failed write"
echo "PASS window rules"
