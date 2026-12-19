#!/usr/bin/env bash
# Verify missing local framework paths select the standalone component path
# without fetching executable framework code unless a ref is opted into, and
# that an opted-in remote load fails closed: only the framework commit pinned
# inside the vendored .installer-support files (ISC_FUNCTIONS_PINNED_REF,
# searched across ALL support files since the refactored owner splits the entry
# files into sibling modules; the manifest source_revision is the export
# content digest, not the commit) may be fetched, the download is staged in a
# mktemp file, sha256-verified against the manifest entry for
# component_loader.sh, and sourced only on an exact match.
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
scratch="$(mktemp -d)"
trap 'rm -rf -- "$scratch"' EXIT
mkdir -p "$scratch/bin" "$scratch/home" "$scratch/isolated-repo"
# A live checkout may have the shared framework as its sibling, whereas a
# worktree does not. Copy only the installer files needed by read-only commands
# so the absent-sibling cases mean the same thing in both locations. The
# manifest alone is copied into .installer-support so the remote-load guard can
# verify downloads against it without offering a local component_loader.sh.
cp -a "$repo_root/install.sh" "$repo_root/lib" "$repo_root/installer" \
  "$scratch/isolated-repo/"
mkdir -p "$scratch/isolated-repo/.installer-support"
cp "$repo_root/.installer-support/manifest.json" \
  "$scratch/isolated-repo/.installer-support/manifest.json"
test_install="$scratch/isolated-repo/install.sh"

# The only ref allowed to trigger a remote framework load: the single full
# commit SHA pinned as ISC_FUNCTIONS_PINNED_REF across all .installer-support
# files (the pin lives in the entry file and its sibling modules, so search
# every support file and require exactly one distinct 40-hex value).
pins="$(grep -rhoE 'ISC_FUNCTIONS_PINNED_REF="?\$\{?ISC_FUNCTIONS_PINNED_REF:-)?([0-9a-f]{40})' \
  "$repo_root/.installer-support" | grep -oE '[0-9a-f]{40}' | sort -u)"
pin_count="$(printf '%s\n' "$pins" | grep -c .)"
[[ "$pin_count" == "1" ]] || { printf 'FAIL: expected exactly one pinned commit SHA across .installer-support, found %s\n' "$pin_count" >&2; exit 1; }
pin="$pins"
[[ "$pin" =~ ^[0-9a-f]{40}$ ]] || { printf 'FAIL: pinned ref %s is not a full commit SHA\n' "$pin" >&2; exit 1; }

# curl test double: records every call; behavior selected by CURL_MODE:
#   fail   - exit 1 without a body
#   pwn    - succeed and return a payload that creates $PWNED_MARKER if sourced
#   honest - succeed and serve the real vendored support file named in the URL
cat >"$scratch/bin/curl" <<'EOF'
#!/usr/bin/env bash
printf 'called\n' >"$FRAMEWORK_CURL_MARKER"
case "${CURL_MODE:-fail}" in
  fail)
    exit 1
    ;;
  pwn)
    out=""
    while (($#)); do
      case "$1" in
        -o|--output) out="$2"; shift 2 ;;
        *) shift ;;
      esac
    done
    printf 'touch "$PWNED_MARKER"\n' >"$out"
    exit 0
    ;;
  honest)
    out="" url=""
    while (($#)); do
      case "$1" in
        -o|--output) out="$2"; shift 2 ;;
        -*) shift ;;
        *) url="$1"; shift ;;
      esac
    done
    name="${url##*/}"
    if [[ "$name" == "manifest.json" ]]; then
      # The manifest published at the pinned commit records that commit as its
      # source_revision; the vendored export instead records the sha256 export
      # content digest, so serve the vendored files map with the ref as the
      # revision, exactly as the remote at the pinned ref would.
      sed "s/\"source_revision\": \".*\"/\"source_revision\": \"${PIN_REF:?}\"/" \
        "$REAL_SUPPORT/$name" >"$out"
    else
      cat "$REAL_SUPPORT/$name" >"$out"
    fi
    exit 0
    ;;
esac
exit 1
EOF
chmod +x "$scratch/bin/curl"

expect_listing() {
  if [[ "$1" != *$'rm_refresh_interval\tResource Monitor update time\ton'* ]]; then
    printf '%s\n' "$2" >&2
    exit 1
  fi
}

run_install() {
  # Run the isolated installer's readonly listing with the curl double active.
  HOME="$scratch/home" \
    PATH="$scratch/bin:$PATH" \
    ISC_FUNCTIONS_DIR= \
    ISC_FUNCTIONS_REF="$1" \
    CURL_MODE="$2" \
    FRAMEWORK_CURL_MARKER="$scratch/curl-called" \
    PWNED_MARKER="$scratch/pwned-marker" \
    PIN_REF="$pin" \
    REAL_SUPPORT="$repo_root/.installer-support" \
    XDG_CACHE_HOME="$scratch/cache" \
    bash "$test_install" --list-components 2>"$scratch/fallback-stderr"
}

# 1. An explicit ISC_FUNCTIONS_DIR is exclusive: no remote load.
rm -f "$scratch/curl-called"
output="$(
  HOME="$scratch/home" \
    PATH="$scratch/bin:$PATH" \
    ISC_FUNCTIONS_DIR="$scratch/missing-framework" \
    ISC_FUNCTIONS_REF= \
    CURL_MODE=fail \
    FRAMEWORK_CURL_MARKER="$scratch/curl-called" \
    bash "$test_install" --list-components 2>"$scratch/fallback-stderr"
)"
if [ -e "$scratch/curl-called" ]; then
  printf 'explicit ISC_FUNCTIONS_DIR triggered a framework download\n' >&2
  exit 1
fi
expect_listing "$output" 'standalone component listing is missing'

# 2. The default path never downloads either.
rm -f "$scratch/curl-called"
output="$(run_install "" fail)"
if [ -e "$scratch/curl-called" ]; then
  printf 'default component listing triggered a framework download\n' >&2
  exit 1
fi
expect_listing "$output" 'default standalone component listing is missing'

# 3. A non-pinned ref fails closed before curl even runs.
rm -f "$scratch/curl-called"
output="$(run_install master fail)"
if [ -e "$scratch/curl-called" ]; then
  printf 'non-pinned ISC_FUNCTIONS_REF=master triggered a framework download\n' >&2
  exit 1
fi
if ! grep -q 'not the pinned framework commit' "$scratch/fallback-stderr"; then
  printf 'missing non-pinned-ref error message\n' >&2
  exit 1
fi
expect_listing "$output" 'fallback listing after refused non-pinned ref is missing'

# 4. The pinned ref downloads, but an unverified body must never be sourced.
#    The pwn payload would create the marker if it were piped through the old
#    source <(printf ...) indirection, so its absence proves fail-closed.
rm -f "$scratch/curl-called" "$scratch/pwned-marker"
output="$(run_install "$pin" pwn)"
if [ ! -e "$scratch/curl-called" ]; then
  printf 'pinned ISC_FUNCTIONS_REF did not attempt a framework download\n' >&2
  exit 1
fi
if [ -e "$scratch/pwned-marker" ]; then
  printf 'unverified download was sourced (printf indirection)\n' >&2
  exit 1
fi
if ! grep -q 'sha256 mismatch' "$scratch/fallback-stderr"; then
  printf 'missing sha256 mismatch error message\n' >&2
  exit 1
fi
expect_listing "$output" 'fallback listing after refused tampered download is missing'

# 5. An honest pinned download (the real vendored component_loader.sh bytes)
#    matches the manifest pin, so it is sourced and the framework activates.
rm -f "$scratch/curl-called"
output="$(run_install "$pin" honest)"
if [ ! -e "$scratch/curl-called" ]; then
  printf 'honest pinned ISC_FUNCTIONS_REF did not attempt a framework download\n' >&2
  exit 1
fi
if grep -q 'WARN: installer component framework unavailable' "$scratch/fallback-stderr"; then
  printf 'honest pinned download was not sourced/activated\n' >&2
  exit 1
fi
expect_listing "$output" 'framework listing after honest pinned download is missing'

printf 'PASS: remote framework load is pinned (%s) and sha256-verified before sourcing\n' "$pin"
