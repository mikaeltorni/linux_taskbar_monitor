#!/usr/bin/env bash
# gnome_extensions.sh — Resource Monitor core install and optional patch components.
#
# Components:
#   - ext_gsettings(ext_dir schema args...): Run gsettings with extension schemadir.
#   - install_resource_monitor_core: Install through rm-monitor and enable.
#   - apply_resource_monitor_* / patch_resource_monitor_* / configure_*: selectable
#     components declared in installer/components.sh.
#
# Sourced by install.sh after rm_monitor_bin.sh and extension_installation.sh.
# When loaded alone (pytest / test_lifecycle.sh), source the helpers if missing.
# Depends on: msg, run_as_target, append_gsettings_list, need_cmd, rm_monitor.

if ! declare -F enable_shell_extension >/dev/null 2>&1; then
  source "$SCRIPT_DIR/lib/extension_installation.sh"
fi
if ! declare -F configure_window_rules_extension >/dev/null 2>&1; then
  source "$SCRIPT_DIR/lib/window_rules_extension.sh"
fi

# ── Enable GNOME Shell extension (idempotent) ────────────────────────────────
ext_gsettings() {
  local ext_dir="$1"
  shift
  run_as_target gsettings --schemadir "$ext_dir/schemas" "$@"
}

# TBM_EXT_DIR is published by install_resource_monitor_core so the
# optional patch components (gradient colors, VRAM, per-disk) can locate the
# extracted extension after the mandatory core has installed it.
TBM_EXT_DIR=""

# resource_monitor_refresh_interval_file - Print the target user's persisted
# refresh-interval file. The plain integer stored here is milliseconds.
resource_monitor_refresh_interval_file() {
  printf '%s\n' "$TARGET_HOME/.config/taskbar-system-status-monitor/refresh-interval-ms"
}

# ── Top-users rolling window (left-click popup) ─────────────────────────────
# The popup ranks processes by what they used over a trailing window rather
# than by an instantaneous reading. TBM is this repository's prefix
# (TaskBar Monitor), so `TBM=10 bash install.sh` means "rank by the last 10 minutes". The value is
# baked into extension.js by the patcher and re-read live from the environment
# by the extension itself, so both paths honour the same variable.

# resource_monitor_top_window_file - Print the persisted window-minutes file.
resource_monitor_top_window_file() {
  printf '%s\n' "$TARGET_HOME/.config/taskbar-system-status-monitor/top-users-window-minutes"
}

# resource_monitor_top_window_minutes - Print the configured window in minutes.
# Prefers a persisted file when present; otherwise honors TBM (default 10).
# Invalid values fall back to 10 so installation stays inside the 1..1440 range
# the injected JavaScript accepts.
resource_monitor_top_window_minutes() {
  local value="${TBM:-10}" file
  file="$(resource_monitor_top_window_file)"
  if [ -f "$file" ]; then
    value="$(tr -d '[:space:]' < "$file")"
  fi
  if [[ ! "$value" =~ ^[0-9]+$ ]] || (( value < 1 || value > 1440 )); then
    msg "Invalid top-users window '$value'; using 10 minutes." >&2
    value=10
  fi
  printf '%s\n' "$value"
}

# persist_resource_monitor_top_window_minutes VALUE - Validate and save the
# window for future standalone and master installer runs.
persist_resource_monitor_top_window_minutes() {
  local value="$1" file dir
  if [[ ! "$value" =~ ^[0-9]+$ ]] || (( value < 1 || value > 1440 )); then
    msg "Top-users window must be a whole number of minutes from 1 to 1440." >&2
    return 2
  fi
  file="$(resource_monitor_top_window_file)"
  dir="$(dirname "$file")"
  run_as_target mkdir -p "$dir"
  printf '%s\n' "$value" | run_as_target tee "$file" >/dev/null
  msg "Saved top-users window: ${value} min."
}

# configure_resource_monitor_top_window - Open a typeable field prefilled with
# the current window. Re-prompts until an integer from 1 through 1440 is
# entered, persists it, and re-patches the extension when it is installed.
configure_resource_monitor_top_window() {
  local current value
  current="$(resource_monitor_top_window_minutes)"
  while true; do
    value=""
    read -r -e -i "$current" -p "Top-users window in minutes (1-1440): " value </dev/tty || return 1
    if persist_resource_monitor_top_window_minutes "$value"; then
      if [ -f "$(resource_monitor_ext_dir)/extension.js" ]; then
        patch_resource_monitor_process_popup || return 1
      else
        msg "Resource Monitor is not installed yet; saved window will apply during installation." >&2
      fi
      return 0
    fi
  done
}

# resource_monitor_top_window_status - Print the menu-friendly current window.
resource_monitor_top_window_status() {
  printf '%s min\n' "$(resource_monitor_top_window_minutes)"
}

# ── Panel spacing mode (stable vs compact) ──────────────────────────────────
# "stable" reserves a tight per-value width so the taskbar does not shift as a
# reading changes digit count. "compact" drops those widths for a narrower
# indicator that shifts slightly. The mode is configurable in the installer and
# persisted like the refresh interval.

# resource_monitor_spacing_file - Print the persisted spacing-mode file path.
resource_monitor_spacing_file() {
  printf '%s\n' "$TARGET_HOME/.config/taskbar-system-status-monitor/panel-spacing-mode"
}

# resource_monitor_spacing_mode - Print the configured spacing mode.
# Prefers a persisted file when present; otherwise honors TBM_SPACING_MODE
# (or defaults to "stable"). Invalid values fall back to "stable".
resource_monitor_spacing_mode() {
  local value="${TBM_SPACING_MODE:-stable}" file
  file="$(resource_monitor_spacing_file)"
  if [ -f "$file" ]; then
    value="$(tr -d '[:space:]' < "$file")"
  fi
  case "$value" in
    stable|compact) ;;
    *) msg "Invalid Resource Monitor spacing mode '$value'; using stable." >&2; value=stable ;;
  esac
  printf '%s\n' "$value"
}

# persist_resource_monitor_spacing_mode MODE - Validate and save the spacing mode.
# Mirrors persist_resource_monitor_refresh_interval naming for the sibling setting.
persist_resource_monitor_spacing_mode() {
  local value="$1" file dir
  case "$value" in
    stable|compact) ;;
    *) msg "Spacing mode must be 'stable' or 'compact'." >&2; return 2 ;;
  esac
  file="$(resource_monitor_spacing_file)"
  dir="$(dirname "$file")"
  run_as_target mkdir -p "$dir"
  printf '%s\n' "$value" | run_as_target tee "$file" >/dev/null
  msg "Saved Resource Monitor panel spacing mode: ${value}."
}

# apply_resource_monitor_spacing_mode - Apply the configured spacing mode to the
# installed Resource Monitor. Sets the *width GSettings to reserved values
# (stable) or 0 (compact) and runs the patch-stable-width CLI in the matching
# mode so the secondary disk-activity reservation (when rm_per_disk applied it)
# and GPU VRAM split follow. Returns 1 when the extension schemas are missing
# so --reconfigure does not mark a false success.
apply_resource_monitor_spacing_mode() {
  local ext_dir mode
  ext_dir="$(resource_monitor_ext_dir)"
  mode="$(resource_monitor_spacing_mode)"
  if [ ! -d "$ext_dir/schemas" ]; then
    msg "Resource Monitor is not installed yet; cannot apply spacing mode." >&2
    return 1
  fi
  msg "Applying Resource Monitor panel spacing mode: ${mode}"
  ensure_rm_monitor_bin || { msg "rm-monitor unavailable; skipping stable-width patch (build with scripts/build_rm_monitor.sh and re-run)"; return 1; }
  rm_monitor apply-panel-widths --mode "$mode" "$ext_dir" || return 1
  if ! rm_monitor patch-stable-width --mode "$mode" "$(resource_monitor_ext_dir)/panel/containers.js"; then
    msg "ERROR: patch-stable-width failed for mode ${mode}" >&2
    return 1
  fi
  _isc_mark_installed "rm_panel_spacing" || true
}

# configure_resource_monitor_spacing - Open a typeable-choice field for the
# spacing mode, persist it, and apply it live when the extension is installed.
configure_resource_monitor_spacing() {
  local current value
  current="$(resource_monitor_spacing_mode)"
  while true; do
    value=""
    read -r -e -i "$current" -p "Resource Monitor panel spacing [stable|compact]: " value </dev/tty || return 1
    case "$value" in
      stable|compact)
        persist_resource_monitor_spacing_mode "$value" || return 1
        if [ -d "$(resource_monitor_ext_dir)/schemas" ]; then
          apply_resource_monitor_spacing_mode || return 1
        else
          msg "Resource Monitor is not installed yet; saved spacing mode will apply during installation." >&2
        fi
        return 0
        ;;
      *) msg "Type 'stable' or 'compact'." >&2 ;;
    esac
  done
}

# resource_monitor_spacing_status - Print the menu-friendly current mode.
resource_monitor_spacing_status() {
  printf '%s\n' "$(resource_monitor_spacing_mode)"
}

# resource_monitor_refresh_interval_ms - Print the configured interval in ms.
# Prefers a persisted file when present; otherwise honors
# TBM_REFRESH_INTERVAL_MS (default 500). Invalid values fall back
# to 500 so installation stays within the supported 100..2000 ms range.
resource_monitor_refresh_interval_ms() {
  local value="${TBM_REFRESH_INTERVAL_MS:-500}" file
  file="$(resource_monitor_refresh_interval_file)"
  if [ -f "$file" ]; then
    value="$(tr -d '[:space:]' < "$file")"
  fi
  if [[ ! "$value" =~ ^[0-9]+$ ]] || (( value < 100 || value > 2000 )); then
    msg "Invalid Resource Monitor update time '$value'; using 500 ms." >&2
    value=500
  fi
  printf '%s\n' "$value"
}

# resource_monitor_refresh_seconds - Convert the configured integer
# milliseconds to the decimal seconds expected by Resource Monitor's schema.
resource_monitor_refresh_seconds() {
  awk -v ms="$(resource_monitor_refresh_interval_ms)" 'BEGIN { printf "%.3f", ms / 1000 }'
}

# persist_resource_monitor_refresh_interval VALUE - Validate and save an
# integer millisecond interval for future standalone and master installer runs.
persist_resource_monitor_refresh_interval() {
  local value="$1" file dir
  if [[ ! "$value" =~ ^[0-9]+$ ]] || (( value < 100 || value > 2000 )); then
    msg "Update time must be a whole number from 100 to 2000 ms." >&2
    return 2
  fi
  file="$(resource_monitor_refresh_interval_file)"
  dir="$(dirname "$file")"
  run_as_target mkdir -p "$dir"
  printf '%s\n' "$value" | run_as_target tee "$file" >/dev/null
  msg "Saved Resource Monitor update time: ${value} ms."
}

# apply_resource_monitor_refresh_interval - Apply the persisted interval to an
# installed Resource Monitor schema. Returns 1 when schemas are missing so
# --reconfigure does not mark a false success; configure persists anyway and
# skips apply until core install.
apply_resource_monitor_refresh_interval() {
  local ext_dir ms
  ext_dir="$(resource_monitor_ext_dir)"
  ms="$(resource_monitor_refresh_interval_ms)"
  if [ ! -d "$ext_dir/schemas" ]; then
    msg "Resource Monitor is not installed yet; cannot apply update time." >&2
    return 1
  fi
  # Persist so detect/uninstall have a component-owned signal beyond the live
  # schema value (core no longer writes refreshtime itself).
  persist_resource_monitor_refresh_interval "$ms" || return 1
  if ! rm_monitor apply-refresh-interval --milliseconds "$ms" "$ext_dir"; then
    msg "Failed to apply Resource Monitor update time; the installed schema may need reconfiguration." >&2
    return 1
  fi
  msg "Applied Resource Monitor update time: ${ms} ms."
  _isc_mark_installed "rm_refresh_interval" || true
}

# configure_resource_monitor_refresh_interval - Open a typeable field prefilled
# with the current value. Re-prompts until an integer from 100 through 2000 is
# entered, persists it, and applies it live when the schema is installed.
configure_resource_monitor_refresh_interval() {
  local current value
  current="$(resource_monitor_refresh_interval_ms)"
  while true; do
    value=""
    read -r -e -i "$current" -p "Resource Monitor update time in ms (100-2000): " value </dev/tty || return 1
    if persist_resource_monitor_refresh_interval "$value"; then
      if [ -d "$(resource_monitor_ext_dir)/schemas" ]; then
        apply_resource_monitor_refresh_interval || return 1
      else
        msg "Resource Monitor is not installed yet; saved update time will apply during installation." >&2
      fi
      return 0
    fi
  done
}

# resource_monitor_refresh_interval_status - Print the menu-friendly current
# interval without changing desktop or repository state.
resource_monitor_refresh_interval_status() {
  printf '%s ms\n' "$(resource_monitor_refresh_interval_ms)"
}

# resource_monitor_ext_dir - Echo the installed Resource Monitor extension dir.
# Falls back to the canonical path derived from the extension id when the core
# has not exported it yet (e.g. a patch component invoked in isolation).
resource_monitor_ext_dir() {
  if [ -n "$TBM_EXT_DIR" ]; then
    printf '%s\n' "$TBM_EXT_DIR"
  else
    printf '%s\n' "$TARGET_HOME/.local/share/gnome-shell/extensions/$TBM_EXTENSION_ID"
  fi
}

# install_resource_monitor_core - Mandatory core: download, verify, patch and
# publish the Resource Monitor extension, so the indicator works regardless of
# which optional components the user selects. rm-monitor keeps the installed
# extension when any step before publishing fails.
# Parameters: none. Returns: 0 when installed and enabled, otherwise 1.
install_resource_monitor_core() {
  local ext_dir="$TARGET_HOME/.local/share/gnome-shell/extensions/$TBM_EXTENSION_ID"
  msg "Installing Resource Monitor taskbar CPU/RAM/disk/ethernet/GPU indicator (core)"
  rm_monitor install-core \
    --url "$TBM_EXTENSION_URL" \
    --sha256 "${TBM_EXTENSION_SHA256:-}" \
    --margin "${TBM_CPU_TEMP_MARGIN_C:-5}" \
    --spacing "$(resource_monitor_spacing_mode)" \
    "$ext_dir" || return 1
  enable_shell_extension "$TBM_EXTENSION_ID" || return 1
  TBM_EXT_DIR="$ext_dir"
  msg "Resource Monitor core installed (refresh interval applied by rm_refresh_interval when selected)."
}

# ── Optional Resource Monitor tweaks (selectable components) ──────────────────
# Each patcher edits the extension files extracted by install_resource_monitor_core.
# The core re-extracts a clean copy on every run, so deselecting a tweak on a
# later run reverts it. Re-running with the tweak selected is idempotent (the
# patch scripts skip already-applied edits).

# patch_resource_monitor_gradient_colors - Replace upstream threshold coloring
# with a smooth value-proportional gradient on the panel indicators.
patch_resource_monitor_gradient_colors() {
  msg "Applying Resource Monitor gradient colors patch"
  ensure_rm_monitor_bin || { msg "rm-monitor unavailable; skipping gradient colors patch"; return 1; }
  if ! rm_monitor patch-colors "$(resource_monitor_ext_dir)/extension.js"; then
    msg "ERROR: patch-colors failed" >&2
    return 1
  fi
  _isc_mark_installed "rm_gradient_colors" || true
}

# patch_resource_monitor_vram - Show GPU VRAM usage without brackets in the panel.
patch_resource_monitor_vram() {
  msg "Applying Resource Monitor VRAM display patch"
  ensure_rm_monitor_bin || { msg "rm-monitor unavailable; skipping VRAM display patch"; return 1; }
  if ! rm_monitor patch-vram "$(resource_monitor_ext_dir)/panel/containers.js"; then
    msg "ERROR: patch-vram failed" >&2
    return 1
  fi
  _isc_mark_installed "rm_vram" || true
}

# patch_resource_monitor_eth_icon - Remove the ethernet display icon while
# keeping the numeric Mbps value and unit. No upstream GSetting hides a single
# icon, so this source patch drops the eth icon argument at its wiring site.
patch_resource_monitor_eth_icon() {
  msg "Applying Resource Monitor ethernet-icon removal patch"
  ensure_rm_monitor_bin || { msg "rm-monitor unavailable; skipping ethernet-icon patch"; return 1; }
  if ! rm_monitor patch-eth-icon "$(resource_monitor_ext_dir)/panel/mainGui.js"; then
    msg "ERROR: patch-eth-icon failed" >&2
    return 1
  fi
  _isc_mark_installed "rm_hide_eth_icon" || true
}

# patch_resource_monitor_process_popup - Left-click shows a popup listing the
# top process users of every panel metric (CPU, RAM, disk IO, network, GPU and
# VRAM) over a rolling window, instead of launching the configured task manager
# (gnome-system-monitor). No upstream GSetting offers this, so the source patch
# rewires the click handling to an in-panel PopupMenu and injects the sampler
# that feeds it. The window is a repository-owned configurable (TBM).
patch_resource_monitor_process_popup() {
  local window
  window="$(resource_monitor_top_window_minutes)"
  msg "Applying Resource Monitor top-users popup (left-click) patch over ${window} min"
  ensure_rm_monitor_bin || { msg "rm-monitor unavailable; skipping process-popup patch"; return 1; }
  if ! rm_monitor patch-process-popup --window-minutes "$window" \
      "$(resource_monitor_ext_dir)/extension.js"; then
    msg "ERROR: patch-process-popup failed" >&2
    return 1
  fi
  # Persist so detect/uninstall have a component-owned signal and later runs
  # keep the same window without re-passing TBM.
  persist_resource_monitor_top_window_minutes "$window" || return 1
  _isc_mark_installed "rm_process_popup" || true
}

# patch_resource_monitor_per_disk - Show each disk device separately in the panel.
patch_resource_monitor_per_disk() {
  msg "Applying Resource Monitor per-disk display patch"
  ensure_rm_monitor_bin || { msg "rm-monitor unavailable; skipping per-disk display patch"; return 1; }
  if ! rm_monitor patch-disk "$(resource_monitor_ext_dir)/panel/containers.js"; then
    msg "ERROR: patch-disk failed" >&2
    return 1
  fi
  _isc_mark_installed "rm_per_disk" || true
}

# patch_resource_monitor_low_resource_flash - Slowly blink the RAM indicator when
# free RAM drops below 15% and the disk-space indicator when under 5% free space
# remains. No upstream GSetting offers panel flashing, so this is a source patch
# over extension.js and services/refreshers.js.
patch_resource_monitor_low_resource_flash() {
  msg "Applying Resource Monitor low-resource flashing patch (RAM < 15% free, disk < 5% free)"
  ensure_rm_monitor_bin || { msg "rm-monitor unavailable; skipping low-resource flashing patch"; return 1; }
  if ! rm_monitor patch-flash "$(resource_monitor_ext_dir)"; then
    msg "ERROR: patch-flash failed" >&2
    return 1
  fi
  _isc_mark_installed "rm_low_resource_flash" || true
}
