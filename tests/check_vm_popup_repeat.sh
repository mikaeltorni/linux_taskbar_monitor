#!/usr/bin/env bash
# Run in a disposable GNOME guest with Resource Monitor installed.
set -euo pipefail
cd "$(dirname "$0")/.."
extension="$HOME/.local/share/gnome-shell/extensions/Resource_Monitor@Ory0n/extension.js"
for pass in 1 2; do
  echo "Popup and flash installation $pass"
  bash install.sh --select rm_process_popup,rm_low_resource_flash
  cleanup=$(sed -n '/^    destroy() {/,/if (this._mainTimer)/p' "$extension")
  for hook in 'this._flashStop();' 'this._topUsersStop();'; do
    [[ $(grep -Fc "$hook" <<<"$cleanup") == 1 ]]
  done
done
