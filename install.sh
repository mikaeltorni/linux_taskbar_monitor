#!/usr/bin/env bash
# install.sh - Install and configure Linux Taskbar Monitor (Resource Monitor
#              patches) and related GNOME Shell extensions.
#
# Tested on Ubuntu 24.04 LTS / GNOME Shell 46. Other distros or Shell majors
# are untested — see README.md "Supported platforms".
#
# Mandatory core (always installed):
#   - Resource Monitor extension (CPU/RAM/disk/GPU indicator)
#
# Optional components (selectable; most default-on — see installer/components.sh):
#   - Resource Monitor refresh interval, gradient colors, VRAM, per-disk,
#     panel spacing, ethernet-icon hide, per-process CPU popup
#   - Window Rules extension (app-rules@local — default-off; Wayland only)
#
# Desktop-wide features that used to live here were moved to owning repos:
#   auto-move-windows → linux_workspaces_setup; Dash-to-Panel / PWA icons →
#   linux_configuration_setup.
#
# Idempotent: re-runs re-extract and re-patch cleanly; apt steps skipped without root.
#
# Usage: bash install.sh        # user-level setup; apt steps skipped and reported
#        sudo bash install.sh   # full setup including apt packages

set -euo pipefail

TARGET_USER="${SUDO_USER:-$USER}"
TARGET_HOME="$(getent passwd "$TARGET_USER" | cut -d: -f6)"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
export ISC_FUNCTIONS_DIR="${ISC_FUNCTIONS_DIR:-}"
RUNTIME_DIR="/run/user/$(id -u "$TARGET_USER")"
DISPLAY_VAL="${DISPLAY:-:0}"
USER_BUS="unix:path=${RUNTIME_DIR}/bus"
# Prefer the installer process env; under sudo that is often empty, so fall back
# to the target user's sessions. Prefer wayland when any session reports it
# (avoids a leftover x11 session making window_rules skip-install on Wayland).
SESSION_TYPE="${XDG_SESSION_TYPE:-}"
if [ -z "$SESSION_TYPE" ]; then
  SESSION_TYPE="$(
    {
      loginctl show-user "$TARGET_USER" -p Sessions --value 2>/dev/null \
        | tr ' ' '\n' | while read -r sid; do
            [ -n "$sid" ] || continue
            typ="$(loginctl show-session "$sid" -p Type --value 2>/dev/null || true)"
            state="$(loginctl show-session "$sid" -p State --value 2>/dev/null || true)"
            printf '%s %s\n' "$state" "$typ"
          done
    } | awk '
      $2=="wayland"{wl=1}
      $2=="x11"||$2=="xorg"{x11=1}
      $1=="active" && ($2=="wayland"||$2=="x11"||$2=="xorg"){active=$2}
      END{
        if(active!=""){print active; exit}
        if(wl){print "wayland"; exit}
        if(x11){print "x11"; exit}
      }'
  )" || true
fi
SESSION_TYPE="${SESSION_TYPE:-unknown}"

# ── Resource Monitor extension settings ───────────────────────────────────────
# Pinned v27 EGO defaults as plain constants (never read from the environment,
# so no env override can weaken them). Pair rule, checked right below: a
# TBM_EXTENSION_URL or TBM_EXTENSION_ID override that
# differs from the pinned default requires a matching
# TBM_EXTENSION_SHA256 override too, else the installer fails
# closed before anything is downloaded.
TBM_DEFAULT_EXTENSION_ID="Resource_Monitor@Ory0n"
TBM_DEFAULT_EXTENSION_URL="https://extensions.gnome.org/extension-data/Resource_MonitorOry0n.v27.shell-extension.zip"
TBM_DEFAULT_EXTENSION_SHA256="761f422933ed8e76b0c4653ae7bce5862902920cb7e9f4de2cec23b899d6d170"
TBM_EXTENSION_ID="${TBM_EXTENSION_ID:-$TBM_DEFAULT_EXTENSION_ID}"
TBM_EXTENSION_URL="${TBM_EXTENSION_URL:-$TBM_DEFAULT_EXTENSION_URL}"
TBM_EXTENSION_SHA256="${TBM_EXTENSION_SHA256:-$TBM_DEFAULT_EXTENSION_SHA256}"
# Pair rule (fail closed): a URL or ID override (set and different from the
# pinned default) with the SHA256 still at the default pin aborts the installer
# immediately; a redirected URL/ID can never ride on the default payload pin.
if { [ "$TBM_EXTENSION_URL" != "$TBM_DEFAULT_EXTENSION_URL" ] \
    || [ "$TBM_EXTENSION_ID" != "$TBM_DEFAULT_EXTENSION_ID" ]; } \
  && [ "$TBM_EXTENSION_SHA256" = "$TBM_DEFAULT_EXTENSION_SHA256" ]; then
  printf 'ERROR: TBM_EXTENSION_URL/ID is overridden but TBM_EXTENSION_SHA256 is not set to a matching override; refusing to install an unverified Resource Monitor zip\n' >&2
  exit 1
fi
# The pinned SHA-256 above is MANDATORY: lib/gnome_extensions.sh refuses to
# install the zip when TBM_EXTENSION_SHA256 is unset/empty (fail
# closed), so an empty value can never silently skip verification here.
# Panel refresh interval in milliseconds. The repository-owned configurator
# persists the selected value; this environment variable supports scripted
# clean installs and defaults to 500 ms.
TBM_REFRESH_INTERVAL_MS="${TBM_REFRESH_INTERVAL_MS:-500}"
# Panel spacing mode: "stable" reserves a tight per-value width so the taskbar
# stays put as metric values change digit count; "compact" drops the reserved
# widths so the indicator is narrower but shifts slightly as digits change. The
# repository persists the selection; this environment variable seeds a clean
# install (defaults to "stable").
TBM_SPACING_MODE="${TBM_SPACING_MODE:-stable}"
# Rolling window, in minutes, that the left-click popup ranks "top process
# users" over. TBM is this repository's prefix (TaskBar Monitor), so
# `TBM=10 bash install.sh` means "rank by the last 10 minutes". The repository persists the selection;
# this environment variable seeds a clean install (defaults to 10) and is also
# read live by the extension, so exporting it into the desktop session changes
# the window without re-patching.
TBM="${TBM:-10}"

# TBM_ENV_VARS - repo-owned environment variables that get an already-exists
# notice when this installer runs.
TBM_ENV_VARS="TBM TBM_CPU_TEMP_MARGIN_C TBM_LIVE_MS TBM_ROWS TBM_EXTENSION_ID TBM_EXTENSION_URL TBM_EXTENSION_SHA256 TBM_REFRESH_INTERVAL_MS TBM_SPACING_MODE TBM_BIN TBM_RUST_IMAGE"

# tbm_env_notice VAR - Print a notice when a repo-owned environment variable is
# already present in the current (exported) environment, a shell rc file, or
# /etc/environment, so a silent override is never surprising. Sets
# TBM_ENV_FOUND=1 when anything was found.
tbm_env_notice() {
  local var="$1" rc value
  value="$(printenv "$var" 2>/dev/null || true)"
  if [ -n "$value" ]; then
    printf 'Notice: %s already exists in the current environment (%s) - the installer will honor it\n' "$var" "$value" >&2
    TBM_ENV_FOUND=1
  fi
  for rc in "$TARGET_HOME/.bashrc" "$TARGET_HOME/.profile" "$TARGET_HOME/.zshrc" /etc/environment; do
    if [ -f "$rc" ] && grep -qE "^[[:space:]]*(export[[:space:]]+)?$var=" "$rc"; then
      value="$(grep -E "^[[:space:]]*(export[[:space:]]+)?$var=" "$rc" | tail -n1 | cut -d= -f2-)"
      printf 'Notice: %s already exists in %s (%s) - the installer will keep/honor the environment value\n' "$var" "$rc" "$value" >&2
      TBM_ENV_FOUND=1
    fi
  done
}
# Surface any pre-existing repo-owned definitions before they take effect;
# when one is already present, also probe the systemd user environment once.
TBM_ENV_FOUND=0
for var in $TBM_ENV_VARS; do
  tbm_env_notice "$var"
done
if [ "$TBM_ENV_FOUND" -eq 1 ] && command -v systemctl >/dev/null 2>&1; then
  sysenv="$(systemctl --user show-environment 2>/dev/null || true)"
  for var in $TBM_ENV_VARS; do
    value="$(printf '%s\n' "$sysenv" | grep -E "^$var=" | tail -n1 | cut -d= -f2- || true)"
    if [ -n "$value" ]; then
      printf 'Notice: %s already exists in the systemd user environment (%s) - the installer will keep/honor it\n' "$var" "$value" >&2
    fi
  done
fi

# Dash-to-Panel now lives in linux_configuration_setup (lib/dash_to_panel.sh),
# which owns desktop layout/panel behavior; its EGO download settings moved with
# it, so this system-monitor repo no longer defines them.


# ── Core helpers (inline to avoid cross-repo sourcing issues) ─────────────────
msg() { printf '[%(%Y-%m-%dT%H:%M:%S%z)T] %s\n' -1 "$*"; }
need_cmd() { command -v "$1" >/dev/null 2>&1; }

run_as_target() {
  if [ "$(id -un)" = "$TARGET_USER" ]; then
    env HOME="$TARGET_HOME" USER="$TARGET_USER" LOGNAME="$TARGET_USER" \
      XDG_RUNTIME_DIR="$RUNTIME_DIR" DBUS_SESSION_BUS_ADDRESS="$USER_BUS" \
      DISPLAY="$DISPLAY_VAL" "$@"
  else
    sudo -H -u "$TARGET_USER" env \
      HOME="$TARGET_HOME" USER="$TARGET_USER" LOGNAME="$TARGET_USER" \
      XDG_RUNTIME_DIR="$RUNTIME_DIR" DBUS_SESSION_BUS_ADDRESS="$USER_BUS" \
      DISPLAY="$DISPLAY_VAL" "$@"
  fi
}

# is_root: Return success when running with root privileges.
is_root() { [ "$(id -u)" -eq 0 ]; }

# Root-only steps skipped during a non-root run; reported at the end.
SUDO_REQUIRED_STEPS=()
note_sudo_required() { SUDO_REQUIRED_STEPS+=("$1"); msg "SKIP (requires sudo): $1"; }
report_sudo_required() {
  [ "${#SUDO_REQUIRED_STEPS[@]}" -eq 0 ] && return 0
  msg "The following steps still require root and were skipped:"
  printf '    - %s\n' "${SUDO_REQUIRED_STEPS[@]}"
  msg "Apply them with: sudo bash install.sh"
}

# append_gsettings_list SCHEMA KEY VALUE — Append VALUE to a GSettings `as` list.
# Reads the live list first. Never invents an empty list on read failure: a
# missing session bus / failed `gsettings get` must abort so we cannot wipe
# org.gnome.shell enabled-extensions down to only the UUID being enabled.
append_gsettings_list() {
  local schema="$1" key="$2" value="$3" current newlist
  if ! current="$(run_as_target gsettings get "$schema" "$key")"; then
    msg "ERROR: gsettings get $schema $key failed (session bus unavailable?); refusing to rewrite list"
    return 1
  fi
  if ! newlist="$(CURRENT="$current" rm_monitor gsettings-strv append "$value")"; then
    msg "ERROR: gsettings-strv append failed for $schema $key (CURRENT was not a parseable list)"
    return 1
  fi
  run_as_target gsettings set "$schema" "$key" "$newlist"
}

# remove_gsettings_list SCHEMA KEY VALUE — Remove VALUE from a GSettings `as` list.
# Same fail-hard read policy as append_gsettings_list.
remove_gsettings_list() {
  local schema="$1" key="$2" value="$3" current newlist
  if ! current="$(run_as_target gsettings get "$schema" "$key")"; then
    msg "ERROR: gsettings get $schema $key failed (session bus unavailable?); refusing to rewrite list"
    return 1
  fi
  if ! newlist="$(CURRENT="$current" rm_monitor gsettings-strv remove "$value")"; then
    msg "ERROR: gsettings-strv remove failed for $schema $key (CURRENT was not a parseable list)"
    return 1
  fi
  run_as_target gsettings set "$schema" "$key" "$newlist"
}

apt_install() {
  local missing=() pkg
  for pkg in "$@"; do dpkg -s "$pkg" >/dev/null 2>&1 || missing+=("$pkg"); done
  [ "${#missing[@]}" -eq 0 ] && return 0
  if ! is_root; then note_sudo_required "apt install ${missing[*]}"; return 0; fi
  DEBIAN_FRONTEND=noninteractive apt install -y "${missing[@]}"
}

# ensure_runtime_deps — Apt-install tools required by the Resource Monitor core
# path when running as root. Non-root runs note the missing packages instead.
ensure_runtime_deps() {
  apt_install curl unzip libglib2.0-bin
}

# ensure_rm_monitor_tools: Build or locate the rm-monitor Rust CLI used for every
# Resource Monitor patch/config helper. Prefers an existing dist/ binary, then
# local cargo, then a Docker/Podman rust image (see scripts/build_rm_monitor.sh).
# When root is available and cargo is missing, apt-install cargo as a fallback
# so a clean Ubuntu install can compile without containers.
#
# Returns:
#   0 when dist/rm-monitor is ready, 1 when it could not be produced.
ensure_rm_monitor_tools() {
  ensure_runtime_deps
  if ensure_rm_monitor_bin; then
    return 0
  fi
  if ! need_cmd cargo; then
    apt_install cargo
  fi
  ensure_rm_monitor_bin
}

# ── Source extension library modules ──────────────────────────────────────────
source "$SCRIPT_DIR/lib/rm_monitor_bin.sh"
source "$SCRIPT_DIR/lib/extension_installation.sh"
source "$SCRIPT_DIR/lib/window_rules_extension.sh"
source "$SCRIPT_DIR/lib/gnome_extensions.sh"
source "$SCRIPT_DIR/lib/lifecycle.sh"

# ── Component selection runtime and manifest ─────────────────────────────────
# The manifest maps each component id to a configure_*/install_* function from
# the lib files sourced above.
# Prefer the bundled public support, then any local framework checkout.
# An explicit ISC_FUNCTIONS_REF opts into an on-demand download when
# no checkout is found. Otherwise load the built-in fallback so this repository
# remains a working standalone installer for core +
# list/detect/default/select/uninstall/reconfigure.
ISC_FRAMEWORK_ACTIVE=0
if [ -n "${ISC_FUNCTIONS_DIR:-}" ]; then
  # Explicit override is exclusive so callers can force the built-in fallback
  # (e.g. ISC_FUNCTIONS_DIR=/nonexistent) without the sibling search winning.
  __isc_search_paths=("$ISC_FUNCTIONS_DIR")
else
  __isc_search_paths=(
    "$SCRIPT_DIR/.installer-support"
    "$SCRIPT_DIR/../linux_installation_scripts_functions"
    "$HOME/projects/linux_installation_scripts_functions"
  )
fi
for __isc_d in "${__isc_search_paths[@]}"; do
  if [ -n "$__isc_d" ] && [ -f "$__isc_d/component_loader.sh" ]; then
    # shellcheck source=/dev/null
    source "$__isc_d/component_loader.sh"
    if declare -F isc_activate_components >/dev/null 2>&1 \
       && isc_activate_components; then
      ISC_FRAMEWORK_ACTIVE=1
      break
    fi
  fi
done
unset __isc_search_paths

# __isc_manifest_string MANIFEST KEY — print the value of a top-level string
# field of a JSON manifest.
# Parameters: $1 - manifest path; $2 - field key.
# Returns: zero and prints the value; non-zero when the key is absent.
__isc_manifest_string() {
  local value
  value="$(grep -m1 -oE "\"$2\"[[:space:]]*:[[:space:]]*\"[^\"]*\"" "$1" 2>/dev/null \
    | sed -E 's/.*:[[:space:]]*"([^"]*)"$/\1/')"
  [ -n "$value" ] || return 1
  printf '%s\n' "$value"
}

# __isc_manifest_file_sha MANIFEST NAME — print the sha256 the manifest pins in
# its "files" map for one support file.
# Parameters: $1 - manifest path; $2 - support file name.
# Returns: zero and prints the 64-hex digest; non-zero when not pinned.
__isc_manifest_file_sha() {
  local digest
  digest="$(grep -m1 -oE "\"$2\"[[:space:]]*:[[:space:]]*\"[0-9a-f]{64}\"" "$1" 2>/dev/null \
    | grep -oE '[0-9a-f]{64}')"
  [ -n "$digest" ] || return 1
  printf '%s\n' "$digest"
}

# __isc_sha256_of FILE — print the sha256 hex digest of one file.
# Parameters: $1 - file path.
# Returns: zero and prints the digest; non-zero when no sha256 tool is available.
__isc_sha256_of() {
  local f="$1"
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum -- "$f" | awk '{print $1}'
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 -- "$f" | awk '{print $1}'
  elif command -v openssl >/dev/null 2>&1; then
    openssl dgst -sha256 -r -- "$f" | awk '{print $1}'
  else
    return 1
  fi
}

# An explicit directory is exclusive. Never fetch and source remote framework
# code on the default path; only an explicitly supplied ref opts into that, and
# even then the ref must be exactly the framework commit pinned in this
# repository's own vendored support files (ISC_FUNCTIONS_PINNED_REF inside
# .installer-support). The manifest's source_revision is the export content
# digest (sha256:<64 hex>), not the commit, so it is checked for that exact
# shape instead of equality with the ref. The download lands in a mktemp file
# and is sha256-verified against the manifest entry for component_loader.sh; it
# is sourced only on an exact match. Any other ref, a checksum mismatch, or a
# missing manifest/pin is an error and nothing is sourced (fail-closed).
ISC_FUNCTIONS_PINNED_REF="33d7d1306ec15a46ac11523c540008efc132af08"
if [ "$ISC_FRAMEWORK_ACTIVE" -eq 0 ] && [ -z "${ISC_FUNCTIONS_DIR:-}" ] \
   && [ -n "${ISC_FUNCTIONS_REF:-}" ]; then
  __isc_ref="${ISC_FUNCTIONS_REF}"
  __isc_url="https://raw.githubusercontent.com/mikaeltorni/linux_installation_scripts_functions/${__isc_ref}/component_loader.sh"
  __isc_manifest="$SCRIPT_DIR/.installer-support/manifest.json"
  __isc_tmp=""
  if [ ! -f "$__isc_manifest" ]; then
    msg "ERROR: ISC_FUNCTIONS_REF is set but $__isc_manifest is missing; refusing to fetch unverified framework code." >&2
  elif [ "$__isc_ref" != "$ISC_FUNCTIONS_PINNED_REF" ]; then
    msg "ERROR: ISC_FUNCTIONS_REF=${__isc_ref} is not the pinned framework commit ${ISC_FUNCTIONS_PINNED_REF}; refusing to fetch." >&2
  elif ! __isc_manifest_pin="$(__isc_manifest_string "$__isc_manifest" source_revision)" \
     || [[ ! "$__isc_manifest_pin" =~ ^sha256:[0-9a-f]{64}$ ]]; then
    msg "ERROR: $__isc_manifest source_revision is not a sha256 export content digest; refusing to fetch." >&2
  elif ! __isc_expected="$(__isc_manifest_file_sha "$__isc_manifest" component_loader.sh)"; then
    msg "ERROR: $__isc_manifest does not pin component_loader.sh; refusing to fetch unverified framework code." >&2
  elif ! need_cmd curl; then
    msg "ERROR: curl is required to fetch component_loader.sh at the pinned ref; refusing to source unverified framework code." >&2
  elif ! __isc_tmp="$(mktemp)"; then
    msg "ERROR: mktemp failed while staging component_loader.sh; refusing to fetch unverified framework code." >&2
  elif ! curl -fsSL "$__isc_url" -o "$__isc_tmp" 2>/dev/null; then
    msg "ERROR: downloading component_loader.sh at ref ${__isc_ref} failed; refusing to source unverified framework code." >&2
  elif ! __isc_actual="$(__isc_sha256_of "$__isc_tmp")"; then
    msg "ERROR: no sha256 tool available to verify component_loader.sh; refusing to source it." >&2
  elif [ "$__isc_actual" != "$__isc_expected" ]; then
    msg "ERROR: sha256 mismatch for downloaded component_loader.sh: expected ${__isc_expected}, got ${__isc_actual}; refusing to source it." >&2
  else
    # Verified byte-for-byte against this repository's own manifest pin.
    # shellcheck source=/dev/null
    source "$__isc_tmp"
    if declare -F isc_activate_components >/dev/null 2>&1 \
       && isc_activate_components; then
      ISC_FRAMEWORK_ACTIVE=1
    fi
  fi
  if [ -n "$__isc_tmp" ]; then
    rm -f -- "$__isc_tmp"
  fi
  unset __isc_ref __isc_url __isc_manifest __isc_tmp __isc_manifest_pin __isc_expected __isc_actual
fi
if [ "$ISC_FRAMEWORK_ACTIVE" -eq 0 ]; then
  # Warnings on stderr only — stdout is reserved for --list-components / --detect.
  msg "WARN: installer component framework unavailable; using built-in standalone fallback." >&2
  msg "      Clone linux_installation_scripts_functions as a sibling (or set ISC_FUNCTIONS_DIR) for the full menu." >&2
  # shellcheck source=/dev/null
  source "$SCRIPT_DIR/lib/standalone_component_fallback.sh"
fi
source "$SCRIPT_DIR/installer/components.sh"

# Refresh the core for full selections and preserve it during reconfiguration.
# Parameters: none.
# Returns: the prerequisite or core installation status.
install_selected_monitor() {
  printf 'parameters=none\n' >&2
  local status=0
  ensure_rm_monitor_tools || status=$?
  if (( status == 0 )); then
    if [[ ${ISC_ARGUMENT_MODE:-} != reconfigure ]]; then
      install_resource_monitor_core || status=$?
    elif ! monitor_core_complete "$(resource_monitor_ext_dir)"; then
      repair_monitor_core "$(resource_monitor_ext_dir)" || status=$?
    fi
  fi
  printf '%s\n' "$status" >&2
  return "$status"
}

# ── Main installer logic ─────────────────────────────────────────────────────
# Readonly / uninstall / reconfigure must not wipe the installed extension.
# Listing/help print only their own output (the master installer parses
# --list-components). --reconfigure re-runs selected install functions against
# the already-extracted tree; core re-extract is reserved for fresh install
# modes (--default / --all / --select / interactive) so deselected patches
# revert cleanly on a full install.

# _validate_select_ids IDS — Every id must exist in ISC_COMPONENTS before core
# re-extract. Empty/unknown selections must not wipe the live extension tree.
_validate_select_ids() {
  local raw="$1" id found entry cid
  local -a tokens=()
  # shellcheck disable=SC2206
  tokens=( ${raw//,/ } )
  if (( ${#tokens[@]} == 0 )); then
    msg "ERROR: --select needs component ids"
    exit 1
  fi
  for id in "${tokens[@]}"; do
    [[ -n "$id" ]] || continue
    found=0
    for entry in "${ISC_COMPONENTS[@]}"; do
      IFS='|' read -r cid _ <<<"$entry"
      if [[ "$cid" == "$id" ]]; then
        found=1
        break
      fi
    done
    if (( found == 0 )); then
      msg "ERROR: unknown component id: $id"
      msg "       Use --list-components to see valid ids."
      exit 1
    fi
  done
}

# The bundled or explicitly selected framework owns complete argument parsing.
# Its core hook runs only after an accepted installation selection.
if [[ "$ISC_FRAMEWORK_ACTIVE" == 1 ]]; then
  ISC_CORE=install_selected_monitor
  component_main "$@"
  exit $?
fi

# Parse the complete single-action operand shape before any core work. The
# component runtime receives these unchanged arguments after this boundary.
case "${1:-}" in
  --select|--reconfigure|--uninstall|--configure-component) expected_arguments=2 ;;
  "") expected_arguments=0 ;;
  *) expected_arguments=1 ;;
esac
if (( $# != expected_arguments )); then
  msg "ERROR: invalid argument count; use one action with its documented operands (--help)." >&2
  exit 2
fi
unset expected_arguments

case "${1:-}" in
  --list-components|--list-configurable-components|--list-select-configure-components|--list-component-config-values|--configure-component|--configure-component=*|--export-selection|--detect|--help|-h|--uninstall|--uninstall=*|--reconfigure|--reconfigure=*)
    component_main "$@"
    exit $?
    ;;
  --select)
    _validate_select_ids "${2:-}"
    ;;
  --select=*)
    _validate_select_ids "${1#--select=}"
    ;;
  --default|--all|"")
    ;;
  -*)
    # Unknown dash-args must not fall through into a fresh core re-extract.
    # The shared framework may "ignore" unknown flags after selection; by then
    # the mandatory core install has already wiped the live extension tree.
    msg "ERROR: unknown argument: $1"
    msg "       Use --help for supported flags (e.g. --list-configurable-components)."
    exit 1
    ;;
  *)
    msg "ERROR: unknown argument: $1"
    msg "       Use --help for supported flags."
    exit 1
    ;;
esac

# On a real terminal the bundled menu must decide before any core deployment.
# Explicit batch modes retain the existing standalone fallback path below.
if [[ $# == 0 && -t 0 && -t 1 && "$ISC_FRAMEWORK_ACTIVE" == 1 ]]; then
  ISC_CORE=install_selected_monitor
  component_main "$@"
  exit $?
fi

msg "=== Linux Taskbar Monitor & GNOME Extensions Setup ==="
# Build the Rust helper CLI before any patch/config step. Listing/detect modes
# above already returned, so this never pollutes --list-components output.
ensure_rm_monitor_tools || {
  msg "ERROR: could not build rm-monitor (install cargo or docker/podman, then re-run)."
  exit 1
}
# Mandatory core: the Resource Monitor indicator always installs so the program
# works regardless of which optional components the user selects below.
install_resource_monitor_core
component_main "$@"
msg "=== Linux Taskbar Monitor Setup Complete ==="
msg "On X11, reload the Shell with Alt+F2, type r, Enter (or log out/in). On Wayland, log out and back in."
