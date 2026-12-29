#!/usr/bin/env bash
# Exercise the public build script without access to host Cargo or containers.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
fixture="$(mktemp -d)"
trap 'rm -rf -- "$fixture"' EXIT
cd "$fixture"
mkdir -p scripts bin src target/release dist
cp "$root/scripts/build_rm_monitor.sh" scripts/
for tool in dirname id mkdir find head grep mktemp mv rm install; do
  ln -s "$(command -v "$tool")" "bin/$tool"
done
touch Cargo.toml Cargo.lock src/main.rs
cat >bin/docker <<'DOCKER'
#!/bin/sh
[ "$MODE" != failed ] || exit 23
printf 'built' >target/release/rm-monitor
DOCKER
chmod +x bin/docker
for mode in failed fresh-failed install-failed success offline-stale offline-unknown offline; do
  echo "checking $mode" >&2
  printf old >dist/rm-monitor
  printf cached >target/release/rm-monitor
  chmod +x dist/rm-monitor target/release/rm-monitor
  touch -d '2000-01-01' dist/rm-monitor
  case "$mode" in
    failed|offline-stale) touch -d '2000-01-01' target/release/rm-monitor ;;
    offline-unknown) rm Cargo.lock ;;
    offline) touch -d "2000-01-01" Cargo.lock ;;
    install-failed)
      rm bin/install
      printf '%s\n' '#!/bin/sh' 'printf partial >"$4"' 'exit 9' >bin/install
      chmod +x bin/install ;;
    success) ln -sf "$(command -v install)" bin/install ;;
  esac
  [[ "$mode" != offline* ]] || rm -f bin/docker
  status=0
  HOME="$fixture" PATH="$fixture/bin" MODE="${mode#fresh-}" /bin/bash scripts/build_rm_monitor.sh --print >out || status=$?
  case "$mode" in
    success|offline)
      [[ "$status" == 0 && "$(cat out)" == "$fixture/dist/rm-monitor" && -x dist/rm-monitor ]]
      expected=built
      [[ "$mode" != offline ]] || expected=cached ;;
    *) [[ "$status" != 0 && ! -s out ]]; expected=old ;;
  esac
  [[ "$(cat dist/rm-monitor)" == "$expected" ]]
  [[ "$(ls -A dist)" == rm-monitor ]]
done
