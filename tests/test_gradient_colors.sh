#!/usr/bin/env bash
# Run the injected panel and disk colour functions in GNOME JavaScript.
set -euo pipefail
cd "$(dirname "$0")/.."
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
rm_monitor="$(bash scripts/build_rm_monitor.sh --print)"

# rust_text NAME - Print the raw string constant NAME from the disk patcher.
# Parameters: constant name. Returns: awk's status.
rust_text() {
  awk -v name="$1" '
    $0 ~ "const " name ": " { on = 1; sub(/.*r#"/, "") }
    on && /"#;/ { sub(/"#;.*/, ""); print; exit }
    on { print }' src/patch_disk/snippets.rs
}

{
  echo 'export default class Fixture {'
  rust_method="$(awk '/^const ORIGINAL_METHOD/ { on = 1; sub(/.*r#"/, "") }
    on && /"#;/ { sub(/"#;.*/, ""); print; exit } on { print }' src/patch_colors.rs)"
  printf '%s\n}\n' "$rust_method"
} >"$stage/extension.js"
"$rm_monitor" patch-colors "$stage/extension.js"
{
  cat "$stage/extension.js"
  rust_text DISK_USAGE_STYLE_HELPER
  rust_text DISK_FREE_SPACE_STYLE_HELPER
  cat tests/gradient_colors.js
} >"$stage/test.js"
gjs -m "$stage/test.js"
