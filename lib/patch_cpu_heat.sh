#!/usr/bin/env bash
# Apply to the extracted Resource Monitor tree before publication.
set -eu
margin=${U2TSSM_CPU_TEMP_MARGIN_C:-5}
if [[ ! $margin =~ ^[0-9]{1,3}$ ]]; then
  echo "U2TSSM_CPU_TEMP_MARGIN_C must be 0–999 whole degrees Celsius" >&2
  exit 1
fi

gui="$1/panel/mainGui.js"
if ! grep -Fq 'indicator._cpuHeat =' "$gui"; then
  grep -Fq 'indicator._cpuValue = _createValueLabel(' "$gui"
  grep -Fq 'addChild(indicator._cpuValue);' "$gui"
  sed -i '
    /indicator\._cpuValue = _createValueLabel(/i\  indicator._cpuHeat = _createValueLabel("");\n  indicator._cpuHeat.hide();
    /addChild(indicator\._cpuValue);/i\  addChild(indicator._cpuHeat);
  ' "$gui"
fi

extension="$1/extension.js"
refresh="$1/services/refreshers.js"
if ! grep -Fq 'installCpuHeat(this, sensorPathByName)' "$extension"; then
  grep -Fq 'if (sensorPathByName.size === 0)' "$extension"
  sed -i '
    1i import {installCpuHeat} from "./cpuHeat.js";
    /if (sensorPathByName.size === 0)/i\        void installCpuHeat(this, sensorPathByName);
  ' "$extension"
fi
if ! grep -Fq 'indicator._refreshHeat?.()' "$refresh"; then
  grep -Fq 'export function refreshCpuValue(indicator) {' "$refresh"
  sed -i '/export function refreshCpuValue(indicator) {/a\  indicator._refreshHeat?.();
  ' "$refresh"
fi
# Shell does not inherit variables exported in the installer terminal.
module=$(mktemp "$1/cpuHeat.js.XXXXXX")
trap 'rm -f "$module"' EXIT
sed "s/^const installedMargin = .*;/const installedMargin = $((10#$margin));/" \
  "$(dirname "$0")/cpuHeat.js" > "$module"
chmod 644 "$module"
mv -f "$module" "$1/cpuHeat.js"
