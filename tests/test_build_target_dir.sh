#!/usr/bin/env bash
# Verify local builds promote the executable from Cargo's configured directory.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
fixture="$(mktemp -d)"
trap 'rm -rf -- "$fixture"' EXIT
mkdir -p "$fixture/repo/scripts" "$fixture/bin"
cp "$root/scripts/build_rm_monitor.sh" "$fixture/repo/scripts/"
cat > "$fixture/bin/cargo" <<'CARGO'
#!/usr/bin/env bash
set -euo pipefail
target="${CARGO_TARGET_DIR:-target}"
mkdir -p "$target/release"
printf '#!/bin/sh\nexit 0\n' > "$target/release/rm-monitor"
chmod +x "$target/release/rm-monitor"
CARGO
chmod +x "$fixture/bin/cargo"

for target in "$fixture/external target" 'relative target' target; do
  rm -f -- "$fixture/repo/dist/rm-monitor"
  result="$(PATH="$fixture/bin:$PATH" CARGO_TARGET_DIR="$target" \
    bash "$fixture/repo/scripts/build_rm_monitor.sh" --print)"
  test "$result" = "$fixture/repo/dist/rm-monitor"
  test -x "$result"
done
printf '%s\n' 'PASS: monitor build promotes the binary from Cargo target directories'
