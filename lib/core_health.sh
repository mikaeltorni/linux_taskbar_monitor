# Files required by the patched indicator and its settings.
RM_CORE_FILES=(
  metadata.json extension.js prefs.js services/settings.js services/refreshers.js
  panel/mainGui.js panel/containers.js schemas/org.gnome.shell.extensions.resource-monitor.gschema.xml
  schemas/gschemas.compiled
)

# Verify the installed extension can supply the indicator and its settings.
# Parameters: $1 - extension directory.
# Returns: zero for a complete installation, one for missing or empty files.
monitor_core_complete() {
  printf 'directory=%s\n' "$1" >&2
  local file
  for file in "${RM_CORE_FILES[@]}"; do
    if [[ ! -f "$1/$file" || ! -s "$1/$file" ]]; then
      printf '1\n' >&2
      return 1
    fi
  done
  printf '0\n' >&2
}

# Allow a recorded installation to reach the repair hook during reconfiguration.
# Parameters: $1 - Resource Monitor component ID.
# Returns: prints live to check component state, 1 for absent or 0 for confirmed repair.
monitor_detection_mode() {
  printf 'id=%s\n' "$1" >&2
  local status=live
  if ! monitor_core_complete "$(resource_monitor_ext_dir)"; then
    status=1
    if [[ ${ISC_ARGUMENT_MODE:-} == reconfigure ]] && declare -F _isc_receipt_dir >/dev/null &&
        [[ -f "$(_isc_receipt_dir)/$1" ]]; then
      status=0
    fi
  fi
  printf '%s\n' "$status" >&2
  printf '%s\n' "$status"
}

# Recover missing files from a verified build without applying default desktop settings.
# Parameters: $1 - installed extension directory.
# Returns: zero after verification, nonzero on staging or recovery failure.
repair_monitor_core() {
  printf 'directory=%s\n' "$1" >&2
  local staging file status=0
  staging="$(run_as_target mktemp -d)" || { printf '1\n' >&2; return 1; }
  run_as_target env GSETTINGS_BACKEND=memory "$TBM_BIN" install-core \
    --url "$TBM_EXTENSION_URL" --sha256 "${TBM_EXTENSION_SHA256:-}" \
    --margin "${TBM_CPU_TEMP_MARGIN_C:-5}" --spacing "$(resource_monitor_spacing_mode)" \
    "$staging/core" || status=$?
  if (( status == 0 )) && monitor_core_complete "$staging/core"; then
    # Restore auxiliary modules too when an entire directory was lost.
    run_as_target cp -an "$staging/core/." "$1/" || status=1
    for file in "${RM_CORE_FILES[@]}"; do
      [[ -f "$1/$file" && -s "$1/$file" ]] && continue
      run_as_target install -D -m 644 "$staging/core/$file" "$1/$file" || { status=1; break; }
    done
    monitor_core_complete "$1" || status=1
  else
    status=1
  fi
  run_as_target rm -rf -- "$staging" || status=1
  printf '%s\n' "$status" >&2
  return "$status"
}
