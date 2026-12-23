# GNOME system monitor configuration

[Back to the README](../README.md)

## Environment variables

All environment variables owned by this repository use the `TBM_` prefix
(`TBM` = TaskBar Monitor). The CPU margin applies on each install; the other
installer seeds apply only when no persisted file exists yet under
`~/.config/taskbar-system-status-monitor/` (the persisted file wins).
`install.sh` prints a notice when any of these is already set in the current
environment, a shell rc file, `/etc/environment`, or the systemd user
environment.

| Variable | Meaning | Default | Read / written |
|---|---|---|---|
| `TBM` | Top-users popup rolling window in minutes (1–1440) | `10` | read by `install.sh` and `lib/gnome_extensions.sh` (seed), and live by the patched extension popup; persisted to `~/.config/taskbar-system-status-monitor/top-users-window-minutes` |
| `TBM_CPU_TEMP_MARGIN_C` | CPU warning margin below Tjmax in whole °C (0–999) | `5` | read by `lib/patch_cpu_heat.sh` and `lib/cpuHeat.js` on each install |
| `TBM_LIVE_MS` | Popup live-refresh interval in ms (100–60000) | `1000` | read live by the patched extension popup (`src/patch_process_popup/template/part2.txt`) |
| `TBM_ROWS` | Popup rows per section (1–20) | `5` | read live by the patched extension popup (`TBM_ROWS_${section}` per-metric overrides: `TBM_ROWS_CPU`, `TBM_ROWS_RAM`, `TBM_ROWS_DISK`, `TBM_ROWS_NET`, `TBM_ROWS_GPU`, `TBM_ROWS_VRAM`) |
| `TBM_EXTENSION_ID` | Resource Monitor extension UUID | `Resource_Monitor@Ory0n` | read by `install.sh` and `src/configure.rs` |
| `TBM_EXTENSION_URL` | EGO zip URL for the extension | pinned v27 URL | read by `install.sh` / `lib/gnome_extensions.sh` |
| `TBM_EXTENSION_SHA256` | SHA-256 pin for the extension zip (mandatory; override must pair with URL/ID override) | pinned v27 checksum | read by `install.sh` / `lib/gnome_extensions.sh` |
| `TBM_REFRESH_INTERVAL_MS` | Panel refresh interval in ms (100–2000) | `500` | read by `install.sh` / `lib/gnome_extensions.sh`; persisted to `~/.config/taskbar-system-status-monitor/refresh-interval-ms` |
| `TBM_SPACING_MODE` | Panel spacing mode, `stable` or `compact` | `stable` | read by `install.sh` / `lib/gnome_extensions.sh`; persisted to `~/.config/taskbar-system-status-monitor/panel-spacing-mode` |
| `TBM_EXT_DIR` | Installed extension directory (published by `install_resource_monitor_core` for the patch components) | extension path under `~/.local/share/gnome-shell/extensions/` | set/read by `lib/gnome_extensions.sh` |
| `TBM_BIN` | Prebuilt `rm-monitor` binary path | built `dist/rm-monitor` | read by `lib/rm_monitor_bin.sh` |
| `TBM_RUST_IMAGE` | Container image for the build fallback | `rust:1.99.1-bookworm` | read by `scripts/build_rm_monitor.sh` |

Generic system variables (`PATH`, `HOME`, `XDG_*`, …) and toolchain variables
(`CARGO_TARGET_DIR`, `CARGO_HOME`, `RUSTUP_HOME`) are not owned by this
repository and keep their standard names.

The shared installer support code reads two more variables, which most people never need:

| Variable | Meaning |
|---|---|
| `ISC_FUNCTIONS_DIR` | Explicit framework checkout (exclusive when set; missing path forces built-in fallback) |
| `ISC_FUNCTIONS_REF` | Opts into downloading the shared framework when no local checkout exists; must equal the pinned commit in `.installer-support/manifest.json`, and the download is sha256-verified against that manifest before it is sourced (anything else is refused) |

## Saved choices

Persisted under `~/.config/taskbar-system-status-monitor/` once chosen in the
installer menu:

| File | Contents |
| --- | --- |
| `refresh-interval-ms` | Panel refresh interval in milliseconds (100–2000, seed 500); converted to the `refreshtime` seconds value in the extension schema |
| `panel-spacing-mode` | `stable` or `compact` |
| `top-users-window-minutes` | Left-click top-users popup time window (1–1440, default 10) |
| `window-rules-skipped-x11` | Marker written when the Wayland-only `window_rules` component is skipped on X11 |
## GSettings keys written by the mandatory core

All keys belong to the schema `org.gnome.shell.extensions.resource-monitor`
inside the installed extension directory. The core writes:

| Key | Value | Meaning |
| --- | --- | --- |
| `extensionposition` | `'right'` | Panel side |
| `displaymode` | `'primary'` | One primary indicator group |
| `iconsstatus` | `true` | Show icons next to values |
| `itemsposition` | `['cpu', 'ram', 'stats', 'space', 'wlan', 'gpu', 'eth']` | Indicator order (Wi-Fi column disabled below) |
| `cpustatus` / `cpufrequencystatus` / `cpuloadaveragestatus` | `true` / `false` / `false` | CPU value shown; frequency and load-average hidden |
| `ramstatus` / `ramunit` / `rammonitor` | `true` / `'numeric'` / `'used'` | RAM used shown numerically |
| `swapstatus` | `false` | Swap hidden |
| `diskspacestatus` / `diskstatsstatus` | `true` / `false` | `/home` free space shown; live IO % off (added by `rm_per_disk`) |
| `netethstatus` / `netunit` / `netunitmeasure` / `netwlanstatus` / `netautohidestatus` | `true` / `'bits'` / `'m'` / `false` / `true` | Ethernet Mbps shown; Wi-Fi hidden; auto-hide on idle |
| `gpustatus` / `gpumemoryunit` / `gpumemoryunitmeasure` / `gpumemorymonitor` / `gpudisplaydevicename` | `true` / `'numeric'` / `'auto'` / `'used'` / `false` | GPU shown when an NVIDIA device is detected |
| `gpudeviceslist` | `rm-monitor report-cuda-devices` output | Detected NVIDIA GPU UUIDs (empty without a GPU) |
| `refreshtime` | owned by the `rm_refresh_interval` component | Seconds, patched to sub-second capability; uninstall resets it to `2.0` |
| `*width` keys | set by `apply_resource_monitor_width_gsettings` | Reserved label widths in `stable` spacing mode |

The remaining upstream keys (colors, gradient, VRAM labels, popup window,
flashing) are patched into the extension source by the optional `rm-*`
components listed in the
[`rm-monitor` command reference](rm-monitor.md), not written as
GSettings values.
