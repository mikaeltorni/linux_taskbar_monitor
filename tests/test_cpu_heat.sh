#!/usr/bin/env bash
set -eu
unset U2TSSM_CPU_TEMP_MARGIN_C
cd "$(dirname "$0")/.."
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
mkdir -p "$stage"/{panel,services}
gui="$stage/panel/mainGui.js"
cat > "$gui" <<'JS'
  indicator._cpuValue = _createValueLabel("--");
  addChild(indicator._cpuValue);
  addChild(indicator._cpuUnit);
JS
echo "        if (sensorPathByName.size === 0) {" > "$stage/extension.js"
echo "export function refreshCpuValue(indicator) {" > "$stage/services/refreshers.js"
for pass in 1 2; do
  bash lib/patch_cpu_heat.sh "$stage"
done
test "$(grep -c 'addChild(indicator._cpuHeat)' "$gui")" = 1
grep -A1 'addChild(indicator._cpuHeat)' "$gui" | grep -F 'addChild(indicator._cpuValue)'
grep -F 'indicator._cpuHeat.hide()' "$gui"
test "$(grep -c 'installCpuHeat(this, sensorPathByName)' "$stage/extension.js")" = 1
test "$(grep -c 'indicator._refreshHeat?.()' "$stage/services/refreshers.js")" = 1
cp tests/cpu_heat.js "$stage/test.js"
gjs -m "$stage/test.js"
U2TSSM_CPU_TEMP_MARGIN_C=30 bash lib/patch_cpu_heat.sh "$stage"
gjs -m "$stage/test.js" 30
U2TSSM_CPU_TEMP_MARGIN_C=5 gjs -m "$stage/test.js"
for invalid in -1 abc '3;4'; do
  if U2TSSM_CPU_TEMP_MARGIN_C="$invalid" bash lib/patch_cpu_heat.sh "$stage"; then
    echo "Unexpectedly accepted $invalid" >&2
    exit 1
  fi
done
gjs -m "$stage/test.js" 30
