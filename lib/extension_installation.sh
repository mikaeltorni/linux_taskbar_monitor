#!/usr/bin/env bash
# extension_installation.sh — GNOME Shell extension enable helper
#
# Components:
#   - enable_shell_extension(ext_id): Append ext_id to enabled-extensions (idempotent).
#
# Sourced by install.sh and by lib/gnome_extensions.sh for standalone tests.
# Depends on: msg, append_gsettings_list.

# enable_shell_extension EXT_ID — Append an extension UUID to enabled-extensions.
#   Idempotent: rm-monitor gsettings-strv append skips duplicates.
#   Args:
#     $1: Extension UUID (e.g. "Resource_Monitor@Ory0n")
enable_shell_extension() {
  local ext_id="$1"
  append_gsettings_list org.gnome.shell enabled-extensions "$ext_id"
}
