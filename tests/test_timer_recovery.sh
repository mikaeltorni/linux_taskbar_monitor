#!/usr/bin/env bash
# Check that stopped Resource Monitor timers are restarted and the patch is idempotent.
set -eu
cd "$(dirname "$0")/.."
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
printf '%s\n' 'this._refreshTaskRunner = new RefreshTaskRunner();' > "$stage/extension.js"
for pass in 1 2; do
  bash lib/patch_timer_recovery.sh "$stage"
done
test "$(grep -c 'installTimerRecovery(this);' "$stage/extension.js")" = 1
test "$(grep -c '^import {installTimerRecovery}' "$stage/extension.js")" = 1
cp tests/timer_recovery.js "$stage/test.js"
gjs -m "$stage/test.js" 2> "$stage/log" || { cat "$stage/log" >&2; exit 1; }
# Recovery must be logged as warnings, because print() does not reach the journal.
for message in 'Restarted stopped timers: _mainTimer' 'Released stuck task: gpu' 'Released stuck process sampler'; do
  grep -F "WARNING" "$stage/log" | grep -F "$message"
done

printf '%s\n' 'unrelated' > "$stage/extension.js"
if bash lib/patch_timer_recovery.sh "$stage"; then
  echo "accepted an extension without the task runner" >&2
  exit 1
fi
grep -Fxq unrelated "$stage/extension.js"
