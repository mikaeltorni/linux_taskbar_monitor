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

| Variable | Default | What it does |
|---|---|---|
| `TBM_REFRESH_INTERVAL_MS` | `500` | Time between panel updates in milliseconds (100–2000) |
| `TBM_SPACING_MODE` | `stable` | Panel spacing: `stable` or `compact` |
| `TBM` | `10` | Minutes averaged in the top-users popup (1–1440) |
| `TBM_CPU_TEMP_MARGIN_C` | `5` | Show the CPU temperature this many whole °C below the processor's limit (0–999) |
| `TBM_ROWS` | `5` | Programs listed in each popup section (1–20) |
| `TBM_ROWS_CPU`, `TBM_ROWS_RAM`, `TBM_ROWS_DISK`, `TBM_ROWS_NET`, `TBM_ROWS_GPU`, `TBM_ROWS_VRAM` | `TBM_ROWS` | Programs listed in that one section |
| `TBM_LIVE_MS` | `1000` | Time between popup updates in milliseconds (100–60000) |
| `TBM_EXTENSION_URL` | pinned v27 download | Install a different Resource Monitor download; also set the checksum below. Other versions are untested |
| `TBM_EXTENSION_SHA256` | checksum of the pinned download | SHA-256 checksum the download must match |
| `TBM_EXTENSION_ID` | `Resource_Monitor@Ory0n` | Extension ID of a replacement download; also set the checksum |
| `TBM_BIN` | builds `dist/rm-monitor` | Use an already built helper program |
| `TBM_RUST_IMAGE` | `rust:1.99.1-bookworm` | Container image used to build the helper with Docker or Podman |

Set installer variables in front of the command, for example
`TBM_CPU_TEMP_MARGIN_C=30 bash install.sh --default`. GNOME Shell itself reads
`TBM_ROWS`, the `TBM_ROWS_*` variables and `TBM_LIVE_MS`. Put those in
`~/.config/environment.d/taskbar-monitor.conf`, one `NAME=value` per line, then
log out and back in.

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
