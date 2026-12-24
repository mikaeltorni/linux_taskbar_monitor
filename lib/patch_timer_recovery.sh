#!/usr/bin/env bash
# Add timer recovery to an extracted or installed Resource Monitor tree.
# Parameters: $1 - extension directory. Returns: 0 when patched, otherwise 1.
set -eu
printf 'extension_dir=%s\n' "$1" >&2
extension="$1/extension.js"
anchor='this._refreshTaskRunner = new RefreshTaskRunner();'
grep -Fq "$anchor" "$extension" || {
  echo "ERROR: Resource Monitor task runner not found in $extension" >&2
  exit 1
}
install -m 644 "$(dirname "$0")/timerRecovery.js" "$1/timerRecovery.js"
if ! grep -Fq 'installTimerRecovery(this);' "$extension"; then
  sed -i "
    1i import {installTimerRecovery} from \"./timerRecovery.js\";
    /this\._refreshTaskRunner = new RefreshTaskRunner();/a\      installTimerRecovery(this);
  " "$extension"
fi
printf 'status=0\n' >&2
