#!/usr/bin/env bash
# Apply to the extracted Resource Monitor tree before publication.
set -eu
gui="$1/panel/mainGui.js"
if ! grep -Fq 'indicator._cpuHeat =' "$gui"; then
  grep -Fq 'indicator._cpuValue = _createValueLabel(' "$gui"
  grep -Fq 'addChild(indicator._cpuValue);' "$gui"
  sed -i '
    /indicator\._cpuValue = _createValueLabel(/i\  indicator._cpuHeat = _createValueLabel("");\n  indicator._cpuHeat.hide();
    /addChild(indicator\._cpuValue);/i\  addChild(indicator._cpuHeat);
  ' "$gui"
fi
