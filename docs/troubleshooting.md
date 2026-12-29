# GNOME system monitor troubleshooting

[Back to the README](../README.md)

If `nvidia-smi` is unavailable, GPU device list configuration is skipped.
If `nvidia-smi` exists but `-L` fails, the installer leaves `gpudeviceslist`
unchanged (it does not write a false empty list).

After core install, the patched Resource Monitor schema is synced into
`~/.local/share/glib-2.0/schemas` so bare `gsettings` matches the extension's
double `refreshtime` range (0.1–60 s).

If `curl`, `unzip`, or `glib-compile-schemas` are missing, re-run with
`sudo bash install.sh` so apt can install `curl`, `unzip`, and `libglib2.0-bin`
(or install those packages yourself).

If `rm-monitor` cannot build, install `cargo` (`sudo apt install cargo` or
rustup) or provide Docker/Podman for `scripts/build_rm_monitor.sh`.

If enable fails with “refusing to rewrite list”, the user session D-Bus is not
reachable from the installer (common over SSH without the session bus). Run the
installer from the logged-in desktop session instead.

If the updated indicator does not appear, save your work and log out and back in.
On X11, you can also use the audible reload helper described in the
[quickstart](../README.md#ubuntu-gnome-system-monitor-quickstart) if it is installed.

If every reading freezes, or the GPU values stay at `--`, GNOME Shell has
probably dropped the monitor's timers. The panel checks for this when the clock
changes, usually once a minute, and restarts them. A reading whose last update
never finished is retried after 30 seconds. To see whether this happened, run:

```bash
journalctl -b | grep -E 'Restarted stopped timers|Released stuck'
```

Installations made before this recovery was added stay frozen until GNOME is
reloaded. Re-run `bash install.sh` and reload the Shell to add it.

If the disk icon has no value next to it, no disk is selected for free space.
Older installs lost the selection when the monitor's preferences were opened on
a computer where `/home` is not a separate partition. Re-run `bash install.sh`,
or select the disk's space option in the monitor's preferences.

If left-click opens the popup once and then stops responding, the installed
`extension.js` predates the `vfunc_event` toggle fix: `PanelMenu.Button` and
`_clickManager` each toggled the menu for the same click, so the two cancelled
out as soon as the menu had rows. Re-run `bash install.sh` (or
`./dist/rm-monitor patch-process-popup "$EXT/extension.js"`) and reload the
Shell.
