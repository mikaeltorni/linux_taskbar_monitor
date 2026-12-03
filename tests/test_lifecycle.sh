#!/usr/bin/env bash
# test_lifecycle.sh - component detection regressions for Resource Monitor.
#
# Verifies the patch-component detect functions read the live extension source
# markers rather than relying on install receipts, so a core re-extract that
# wipes the patches is detected as absent.

set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"

TARGET_HOME="$(mktemp -d)"
trap 'rm -rf "$TARGET_HOME"' EXIT

# resource_monitor_ext_dir / _rm_ext_* helpers live in gnome_extensions.sh and
# lifecycle.sh; source both so the detect functions resolve the extension paths.
RESOURCE_MONITOR_EXTENSION_ID="Resource_Monitor@Ory0n"
SCRIPT_DIR="$ROOT_DIR"
msg() { :; }
source "$ROOT_DIR/lib/gnome_extensions.sh"
source "$ROOT_DIR/lib/lifecycle.sh"

fail() {
  printf 'FAIL: %s\n' "$*" >&2
  exit 1
}

EXT_DIR="$TARGET_HOME/.local/share/gnome-shell/extensions/$RESOURCE_MONITOR_EXTENSION_ID"
mkdir -p "$EXT_DIR/panel" "$EXT_DIR/services"

# run_as_target: detect functions only read files, so dispatch plain commands.
run_as_target() { "$@"; }

# --- Absent state: clean core re-extract has no patch markers ---------------
detect_rm_gradient_colors && fail "detect_rm_gradient_colors should reject a clean extension.js"
detect_rm_per_disk && fail "detect_rm_per_disk should reject a clean refreshers.js"
detect_rm_vram && fail "detect_rm_vram should reject unpatched bracket labels"
detect_rm_hide_eth_icon && fail "detect_rm_hide_eth_icon should reject clean mainGui.js"
detect_rm_process_popup && fail "detect_rm_process_popup should reject clean extension.js"
detect_rm_low_resource_flash && fail "detect_rm_low_resource_flash should reject clean extension.js"
detect_window_rules && fail "detect_window_rules should reject missing app-rules@local"

# --- Present state: patch markers injected ---------------------------------
POPUP_MARKER='Process popup: top resource users per metric over a rolling window'
printf '_gradientGetUsageColor\n%s\nconst patchedMinutes = 60;\n' "$POPUP_MARKER" >"$EXT_DIR/extension.js"
printf 'function getDiskUsagePercentStyle() {}\n' >"$EXT_DIR/services/refreshers.js"
# Unpatched containers.js still has bracket labels; vram detect must stay false.
printf 'const separatorStart = _createBracketLabel("[", [\n' >"$EXT_DIR/panel/containers.js"
printf '// clean ethernet wiring\n' >"$EXT_DIR/panel/mainGui.js"
detect_rm_gradient_colors || fail "detect_rm_gradient_colors should accept a patched extension.js"
detect_rm_per_disk || fail "detect_rm_per_disk should accept a patched refreshers.js"
detect_rm_vram && fail "detect_rm_vram should reject unpatched bracket labels"
detect_rm_process_popup && fail "detect_rm_process_popup should reject a marker without the persisted window"
mkdir -p "$(dirname "$(resource_monitor_top_window_file)")"
printf '60\n' >"$(resource_monitor_top_window_file)"
detect_rm_process_popup || fail "detect_rm_process_popup should accept marker plus matching baked window"
# Reconfiguring the window must show as "not installed" until extension.js is
# re-patched, otherwise --reconfigure would silently skip the rewrite.
printf '90\n' >"$(resource_monitor_top_window_file)"
detect_rm_process_popup && fail "detect_rm_process_popup should reject a window that no longer matches the patched source"
printf '60\n' >"$(resource_monitor_top_window_file)"
# Low-resource flash detect keys off the flash support block in extension.js.
FLASH_MARKER='// ── Low-resource flash support (patched by rm-monitor patch-flash) ──'
detect_rm_low_resource_flash && fail "detect_rm_low_resource_flash should reject an extension.js without the flash marker"
printf '%s\n' "$FLASH_MARKER" >>"$EXT_DIR/extension.js"
detect_rm_low_resource_flash || fail "detect_rm_low_resource_flash should accept the flash marker in extension.js"
detect_rm_hide_eth_icon && fail "detect_rm_hide_eth_icon should reject unpatched mainGui.js"

# --- VRAM / eth-icon patched state ----------------------------------------
printf 'const spaceSep = new St.Label({}); // Space separator between GPU usage and VRAM (no brackets)\n' >"$EXT_DIR/panel/containers.js"
detect_rm_vram || fail "detect_rm_vram should accept the patched (bracket-free) containers.js"
printf '// Ethernet icon removed: value/unit kept, icon omitted\n' >"$EXT_DIR/panel/mainGui.js"
detect_rm_hide_eth_icon || fail "detect_rm_hide_eth_icon should accept the eth-icon marker"

# --- Panel spacing detection is mode-aware ----------------------------------
# Stable is present when either reservation marker is in containers.js: the
# disk-space secondary activity marker and/or the GPU VRAM width-split marker
# (GPU-only happens when rm_per_disk was not selected). Compact requires the
# positive compact marker from patch-stable-width --mode compact.
DISK_MARKER='Space separator between disk-space activity percent and its unit (stable width)'
GPU_MARKER='VRAM value (0-99 GB, 2 digits) gets its own tighter reserved'
COMPACT_MARKER='Resource Monitor panel spacing: compact (no reserved widths)'
printf '%s\n' "$DISK_MARKER" >"$EXT_DIR/panel/containers.js"
RESOURCE_MONITOR_SPACING_MODE=stable detect_rm_panel_spacing || fail "detect_rm_panel_spacing should report installed via disk marker"
rm -f "$EXT_DIR/panel/containers.js"
RESOURCE_MONITOR_SPACING_MODE=compact detect_rm_panel_spacing && fail "detect_rm_panel_spacing should reject a missing containers.js"
printf '%s\n' "$DISK_MARKER" >"$EXT_DIR/panel/containers.js"
RESOURCE_MONITOR_SPACING_MODE=stable detect_rm_panel_spacing || fail "detect_rm_panel_spacing should still detect the disk marker in stable mode"
RESOURCE_MONITOR_SPACING_MODE=compact detect_rm_panel_spacing && fail "detect_rm_panel_spacing must treat a present disk marker as NOT installed in compact mode"
# GPU-only stable (soft-skip disk path when rm_per_disk was not selected).
printf '%s\n' "$GPU_MARKER" >"$EXT_DIR/panel/containers.js"
RESOURCE_MONITOR_SPACING_MODE=stable detect_rm_panel_spacing || fail "detect_rm_panel_spacing should report installed via GPU marker alone"
RESOURCE_MONITOR_SPACING_MODE=compact detect_rm_panel_spacing && fail "detect_rm_panel_spacing must treat a present GPU marker as NOT installed in compact mode"
# Marker-free upstream must NOT count as compact (false-positive fix).
printf '// no stable-width markers\n' >"$EXT_DIR/panel/containers.js"
RESOURCE_MONITOR_SPACING_MODE=compact detect_rm_panel_spacing && fail "detect_rm_panel_spacing must reject marker-free containers in compact mode"
RESOURCE_MONITOR_SPACING_MODE=stable detect_rm_panel_spacing && fail "detect_rm_panel_spacing must reject marker-free containers in stable mode"
# Positive compact marker with no stable markers => installed.
printf '// Resource Monitor panel spacing: compact (no reserved widths)\n' >"$EXT_DIR/panel/containers.js"
RESOURCE_MONITOR_SPACING_MODE=compact detect_rm_panel_spacing || fail "detect_rm_panel_spacing should report compact when compact marker is present"
RESOURCE_MONITOR_SPACING_MODE=stable detect_rm_panel_spacing && fail "detect_rm_panel_spacing must reject compact marker in stable mode"

# --- Window rules requires a real extension tree (metadata.json) ------------
mkdir -p "$TARGET_HOME/.local/share/gnome-shell/extensions/app-rules@local"
detect_window_rules && fail "detect_window_rules should reject a bare app-rules@local dir without metadata.json"
printf '{}\n' >"$TARGET_HOME/.local/share/gnome-shell/extensions/app-rules@local/metadata.json"
detect_window_rules || fail "detect_window_rules should accept app-rules@local with metadata.json"
rm -rf "$TARGET_HOME/.local/share/gnome-shell/extensions/app-rules@local"
detect_window_rules && fail "detect_window_rules should reject removed app-rules@local"
# X11 skip marker must satisfy detect on X11 so configure no-ops do not loop.
mkdir -p "$TARGET_HOME/.config/taskbar-system-status-monitor"
printf 'skipped\n' >"$TARGET_HOME/.config/taskbar-system-status-monitor/window-rules-skipped-x11"
SESSION_TYPE=x11 detect_window_rules || fail "detect_window_rules should accept the X11 skip marker on X11"
SESSION_TYPE=wayland detect_window_rules && fail "detect_window_rules must ignore X11 skip marker on Wayland"
rm -f "$TARGET_HOME/.config/taskbar-system-status-monitor/window-rules-skipped-x11"
SESSION_TYPE=x11 detect_window_rules && fail "detect_window_rules should reject after skip marker removal"

# --- Refresh interval detect needs persist file + matching schema value ----
mkdir -p "$EXT_DIR/schemas"
mkdir -p "$TARGET_HOME/.config/taskbar-system-status-monitor"
printf '500\n' >"$TARGET_HOME/.config/taskbar-system-status-monitor/refresh-interval-ms"
ext_gsettings() {
  # $1 = ext_dir; remaining args are gsettings argv. Stub refreshtime get.
  shift
  if [ "${1:-}" = get ] && [ "${3:-}" = refreshtime ]; then
    printf '%s\n' "${STUB_REFRESHTIME:-0.500}"
    return 0
  fi
  return 1
}
STUB_REFRESHTIME=0.500 RESOURCE_MONITOR_REFRESH_INTERVAL_MS=500 \
  detect_rm_refresh_interval || fail "detect_rm_refresh_interval should match 500 ms -> 0.500 s"
# gsettings often prints `0.5` for the same double; string equality must not fail.
STUB_REFRESHTIME=0.5 RESOURCE_MONITOR_REFRESH_INTERVAL_MS=500 \
  detect_rm_refresh_interval || fail "detect_rm_refresh_interval should treat 0.5 and 0.500 as equal"
# Persist file wins over ENV, so rewrite the file to force a schema mismatch.
printf '1000\n' >"$TARGET_HOME/.config/taskbar-system-status-monitor/refresh-interval-ms"
STUB_REFRESHTIME=0.500 \
  detect_rm_refresh_interval && fail "detect_rm_refresh_interval should reject a mismatched refreshtime"
printf '500\n' >"$TARGET_HOME/.config/taskbar-system-status-monitor/refresh-interval-ms"
# Schema match alone is not enough when the component persist file is absent.
rm -f "$TARGET_HOME/.config/taskbar-system-status-monitor/refresh-interval-ms"
STUB_REFRESHTIME=0.500 RESOURCE_MONITOR_REFRESH_INTERVAL_MS=500 \
  detect_rm_refresh_interval && fail "detect_rm_refresh_interval should reject when persist file is missing"
printf '500\n' >"$TARGET_HOME/.config/taskbar-system-status-monitor/refresh-interval-ms"
rm -rf "$EXT_DIR/schemas"
detect_rm_refresh_interval && fail "detect_rm_refresh_interval should reject a missing schemas dir"

printf 'test_lifecycle.sh: all assertions passed\n'
