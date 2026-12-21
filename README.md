# Linux Taskbar Monitor — Ubuntu GNOME System Monitor

This repository is part of [Mt_stack](https://github.com/mikaeltorni/mt_stack), a collection of independent Linux setup projects.

[![Last commit](https://img.shields.io/github/last-commit/mikaeltorni/linux_taskbar_monitor)](https://github.com/mikaeltorni/linux_taskbar_monitor/commits/master)
[![Commit activity](https://img.shields.io/github/commit-activity/m/mikaeltorni/linux_taskbar_monitor)](https://github.com/mikaeltorni/linux_taskbar_monitor/graphs/commit-activity)
[![Issues](https://img.shields.io/github/issues/mikaeltorni/linux_taskbar_monitor)](https://github.com/mikaeltorni/linux_taskbar_monitor/issues)

Linux Taskbar Monitor is an Ubuntu GNOME system monitor installer that adds CPU, memory, disk, network, and GPU metrics to the GNOME panel.

The installer patches **Resource Monitor** for Ubuntu 24.04 and GNOME Shell 46.
Its compact panel shows CPU and RAM usage, `/home` free space and disk activity,
GPU/VRAM, and Ethernet throughput.

<img width="805" height="50" alt="GNOME top panel displaying compact Resource Monitor system metrics" src="https://github.com/user-attachments/assets/980a757e-333b-420c-9379-ab38b7c7d082" />

## Ubuntu GNOME system monitor quickstart

Clone the repository and list its installer components:

```bash
git clone https://github.com/mikaeltorni/linux_taskbar_monitor.git
cd linux_taskbar_monitor
bash install.sh --list-components
```

The list includes refresh interval, VRAM, per-disk metrics, panel spacing,
and the process popup. See [Installation](#installation) to apply the patches
in a GNOME desktop session.

## Contents

- [Supported platforms](#supported-platforms)
- [What it installs](#what-it-installs)
- [Technology stack](#technology-stack)
- [Installation](#installation)
- [Development workflow](#development-workflow)
- [Project structure](#project-structure)
  - [`rm-monitor` subcommands](#rm-monitor-subcommands)
- [Configuration](#configuration)
  - [Panel spacing (stable vs compact)](#panel-spacing-stable-vs-compact)
- [Component selection](#component-selection)
- [Troubleshooting](#troubleshooting)
  - [Top-users window](#top-users-window)
- [FAQ](#faq)
- [Extended features](#extended-features)
- [Disclaimer](#disclaimer)

## Supported platforms

**Tested on:** Ubuntu 24.04.5 LTS (x86_64) with GNOME Shell 46 on X11 — the
workstation VM used for verification (GNOME 46 is the version Ubuntu 24.04 ships).
Building the `rm-monitor` helper needs cargo/rustc 1.75+; the tracked Rust
dependencies support Ubuntu 24.04's packaged cargo/rustc 1.75.

**Not guaranteed elsewhere.** Other Ubuntu versions, other distributions, or
other GNOME Shell major versions may work if they can run Resource Monitor v27
and accept the same patch shapes, but they are untested. Treat anything outside
Ubuntu 24.04 + GNOME 46 as best-effort: run the installer on a throwaway session
first, and expect patch or schema mismatches if upstream Resource Monitor or
Shell APIs differ.

This repository is **fully standalone**: `bash install.sh` is enough. Soft
loading of the optional `linux_installation_scripts_functions` helper framework
from a local checkout powers the interactive component menu and config export.
Without that checkout, the installer uses a built-in fallback that still
supports `--default` / `--all` / `--select` / `--list-components` / `--detect` /
`--reconfigure` / `--uninstall`. Set `ISC_FUNCTIONS_DIR` to an explicit checkout
to force the full framework, or to a missing path to force the fallback.
Set `ISC_FUNCTIONS_REF` only when you explicitly want to download and run the
shared framework from that Git ref. The remote load fails closed: the ref must
be exactly the framework commit pinned in the vendored `.installer-support`
files (`ISC_FUNCTIONS_PINNED_REF`; the manifest's `source_revision` records the
export content digest instead), the download is staged in a temp file and
sha256-verified against the manifest entry for `component_loader.sh`, and it is
sourced only on an exact match — any other ref, a checksum mismatch, or a
missing manifest is an error and nothing is sourced.

> **Repository identity:** the GitHub repository, local checkout, installer
> `ISC_REPO_NAME`, installation-config `repo` field, and master orchestrator
> entry all use `linux_taskbar_monitor`. Existing clones can update their
> `origin` URL to `https://github.com/mikaeltorni/linux_taskbar_monitor.git`.

## What it installs

It downloads Resource Monitor v27 (SHA-256-pinned zip) and configures the
panel for CPU, RAM, `/home` disk usage/activity, ethernet, and GPU status. The
mandatory core also enables configurable 100–2000 ms refreshes (500 ms by
default). Optional default-on components then patch GPU VRAM display, per-disk
rows, gradient colors, ethernet icon hide, process popup, panel spacing, and
low-resource flashing — unless you deselect them.

The extension is deployed to
`~/.local/share/gnome-shell/extensions/Resource_Monitor@Ory0n/`, its schema is
compiled and synced to `~/.local/share/glib-2.0/schemas`, and the UUID is
appended to `org.gnome.shell enabled-extensions`.

Resource Monitor is developed by [0ry0n](https://github.com/0ry0n/Resource_Monitor)
under GPL-3.0. The installer downloads and patches that extension; the
installed extension remains subject to its upstream license. This repository's
MIT license covers the files distributed here.

[Linux Taskbar Window Count](https://github.com/mikaeltorni/linux_taskbar_window_count)
adds per-app window badges to the dock and can run alongside these panel metrics.

## Technology Stack

- Bash `install.sh` for GNOME Shell integration and the shared component menu.
- Rust `rm-monitor` CLI (Cargo) for every patch, GSettings helper, and GPU/disk
  discovery step — no Node.js or Python runtime required at install time.
- Optional Docker/Podman Rust image when local `cargo` is unavailable
  (`scripts/build_rm_monitor.sh`).

## Installation

```bash
bash install.sh                 # user-level; apt steps skipped and reported
sudo bash install.sh            # also apt-installs missing packages (e.g. cargo)
```

The installer builds `dist/rm-monitor` on demand (local cargo, apt `cargo`, or
container), downloads Resource Monitor, applies patches, and writes GSettings.
Without the shared component framework, its standalone path still applies all
default-on components. A sudo install stages patches for the desktop user.
The tracked Rust dependencies support the Ubuntu 24.04 `cargo`/`rustc` 1.75
packages; builds use `Cargo.lock` without changing dependency versions.
Core install requires a running `gnome-shell` whose version can be parsed: that
value is pinned into `metadata.json` (version `9999`) so extensions.gnome.org
cannot overwrite local patches on reload. Extract, refresh patch, and metadata
pin run in a staging directory first; the live extension tree is replaced only
after those steps succeed, so a patch/pin failure leaves a previous install
intact. Later GSettings/enable failures can still leave a freshly published
tree that needs a re-run.

After installation on X11, press Alt+F2, type `r`, and press Enter to load the
edited extension code in place. On Wayland, log out and back in before testing
the extension changes.

## Development Workflow

`bash scripts/check.sh` runs the full local/CI gate in order and exits 1 at
the first failure: (1) `cargo fmt --all -- --check`, (2) `cargo clippy
--locked --all-targets -- -D warnings`, (3) `cargo test --locked`,
(4) `bash -n` on every shell script, (5) `python3 -m pytest tests -q`,
(6) `bash tests/test_lifecycle.sh` (component detect lifecycle regressions).
The individual Python checks (`tests/check_argument_arity.py`,
`check_standalone_public.py`, `check_export_stream.py`, `check_menu_cancel.py`,
`check_vm_menu_preserves.py` with `MT_STACK_VM_TEST=1`) are covered by the
pytest step.

```bash
# Full local / CI gate (fmt, clippy, cargo test, bash -n, pytest, lifecycle)
bash scripts/check.sh

# Test the installed warning logic with simulated readings (requires gjs)
bash tests/test_cpu_heat.sh

# Build the helper CLI when iterating on patchers
bash scripts/build_rm_monitor.sh

# Installer surface smoke (after a successful check)
./install.sh --list-components
./install.sh --list-configurable-components
./install.sh --detect
```

## Project Structure

- `install.sh` — downloads, patches, configures, and enables Resource Monitor.
- `src/` — Rust sources for the `rm-monitor` CLI (see `rm-monitor --help`).
- `scripts/build_rm_monitor.sh` — build into `dist/rm-monitor` (cargo or container).
  Local Cargo builds honor `CARGO_TARGET_DIR` and copy the resulting executable into `dist/`.
- `lib/` — Bash installer modules (extension install, patch wrappers, lifecycle,
  and `standalone_component_fallback.sh` when the shared framework is missing).
- `installer/components.sh` — selectable component manifest for the shared menu.
- `installation_configs/` — default/empty selection snapshots for the orchestrator.
- `tests/` — installer contract tests; patch behavior is covered by `cargo test`.

### `rm-monitor` subcommands

| Subcommand | Role |
|---|---|
| `gsettings-strv` | Append/remove values in a GSettings `as` list (`CURRENT=…`) |
| `report-cuda-devices` | NVIDIA GPU device list for `gpudeviceslist` |
| `configure-resource-monitor` | Display-mode GSettings (GPU/disk); see flags below |
| `patch-extension-metadata` | Shell version + optional version pin |
| `patch-refresh` | Sub-second refresh capability |
| `patch-vram` | Remove VRAM bracket labels |
| `patch-disk` | Free space + live IO activity % |
| `patch-colors` | 256-step gradient indicator colors |
| `patch-eth-icon` | Hide ethernet icon, keep Mbps |
| `patch-process-popup` | Left-click top-users popup; `--window-minutes N` |
| `patch-flash` | Slow RAM/disk low-resource flashing; `--ram-free-percent N` (15), `--disk-free-percent N` (5), `--interval-ms N` (1000), `--dim-opacity N` (128) |
| `patch-stable-width` | `--mode stable\|compact` reserved widths |

`configure-resource-monitor` flags:

| Flag | Effect |
|---|---|
| `--disk-space-gb` | Free space in GB for `/home` only (installer default) |
| `--disk-space-perc-home-only` | `/home` used percentage |
| `--gpu-memory-perc` | GPU memory as used/total % |
| `--schema-dir PATH` | Extension schemas directory (auto-detected when omitted) |

`--disk-space-perc` remains as a hidden legacy alias for `--disk-space-gb`.
Passing `--disk-space-gb` alone does not change `gpumemoryunit`; pass
`--gpu-memory-perc` when you want GPU memory shown as a percentage. The
installer sets `gpumemoryunit` to numeric itself after configure.

## Configuration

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

### `rm-monitor` positional arguments and flags

Beyond the subcommand table above: `patch-extension-metadata <ext-dir>
<shell-version> [pin]`, `patch-process-popup <ext-dir> [--window-minutes N]`,
`patch-flash <ext-dir> [--ram-free-percent N] [--disk-free-percent N]
[--interval-ms N] [--dim-opacity N]`, `patch-stable-width <ext-dir> --mode
stable|compact`, `configure-resource-monitor --schema-dir PATH
[--disk-space-gb | --disk-space-perc-home-only | --gpu-memory-perc]`,
`gsettings-strv append|remove <value>` with `CURRENT=…` in the environment.
| `ISC_FUNCTIONS_DIR` | Explicit framework checkout (exclusive when set; missing path forces built-in fallback) |
| `ISC_FUNCTIONS_REF` | Opts into downloading the shared framework when no local checkout exists; must equal the pinned commit in `.installer-support/manifest.json`, and the download is sha256-verified against that manifest before it is sourced (anything else is refused) |

Persisted under `~/.config/taskbar-system-status-monitor/` once chosen in the
installer menu:

| File | Contents |
| --- | --- |
| `refresh-interval-ms` | Panel refresh interval in milliseconds (100–2000, seed 500); converted to the `refreshtime` seconds value in the extension schema |
| `panel-spacing-mode` | `stable` or `compact` |
| `top-users-window-minutes` | Left-click top-users popup time window (1–1440, default 10) |
| `window-rules-skipped-x11` | Marker written when the Wayland-only `window_rules` component is skipped on X11 |

### GSettings keys written by the mandatory core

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
components listed under `rm-monitor` subcommands above, not written as
GSettings values.

### Panel spacing (stable vs compact)

Every Resource Monitor value label is right-aligned and given a tight reserved
pixel width in **stable** mode so the panel does not jump when digit counts
change. **Compact** mode drops those widths for a narrower indicator. Choose
the mode via the installer's `rm_panel_spacing` component (or
`TBM_SPACING_MODE` / the persisted file under
`~/.config/taskbar-system-status-monitor/`).

The five upstream `*width` GSettings keys are applied by the mandatory core
(and again when the spacing component runs). The secondary disk-activity and
VRAM split reservations that have no upstream GSetting are applied by
`rm-monitor patch-stable-width` when `rm_panel_spacing` is selected.

Ethernet is placed last (rightmost) and remains the single visible network
column; Wi-Fi is disabled to avoid duplicating the connection reading. The
ethernet icon is hidden while Mbps values stay visible. Disk free space shows
as colored GB with a secondary activity %. Its gradient uses the filesystem's
current capacity: 0 GB free is red, half free is yellow, and fully free is
green.

### CPU temperature warning

The core installer adds a temperature just before CPU usage when the CPU
reaches the configured margin below its maximum junction temperature (Tjmax).
The default margin is 5°C.
While visible, the temperature fades from red to white over one second and
back to red over the next second. It stays fully opaque. The pulse stops
when the temperature is hidden and leaves the CPU percentage unchanged.

For example, the [Ryzen 7 7800X3D](https://www.amd.com/en/products/processors/desktops/ryzen/7000-series/amd-ryzen-7-7800x3d.html)
has an 89°C limit, so the panel can show `84° 62%`. The warning stays visible
above the limit and disappears below the threshold. Only the displayed
temperature is rounded. Leave the separate upstream temperature display off
to avoid a second reading.

Set the margin when installing. A 30°C margin starts the warning at 59°C
on the 7800X3D.

```bash
TBM_CPU_TEMP_MARGIN_C=30 bash install.sh
```

The installer saves the margin in the extension until the next install.
A valid value in GNOME Shell’s own environment takes precedence at startup.
Exporting it in a terminal alone has no effect on a running panel.

Intel systems use the [Linux coretemp driver](https://docs.kernel.org/hwmon/coretemp.html)
and the `tempN_crit` limit for Package id 0. For AMD, the installer uses
`k10temp` Tctl and the following desktop Ryzen models.

| Tjmax | Ryzen models |
| --- | --- |
| 89°C | 7800X3D, 7900X3D, 7950X3D |
| 90°C | 5600, 5700X, 5700X3D, 5800X, 5800X3D, 5900X, 5950X |
| 95°C | 3600, 5600X, 7600, 7600X, 7700, 7700X, 7900X, 7950X, 9600X, 9700X, 9800X3D, 9900X, 9950X, 9950X3D |

An unavailable sensor or unknown limit leaves the warning hidden. No extra
sensor package or configuration is required. The core runs
`bash lib/patch_cpu_heat.sh EXT_DIR` on the extracted Resource Monitor tree
before publishing it.

### Low-resource flashing

The `rm_low_resource_flash` component (default on) makes the panel warn when a
resource runs low: the RAM indicator starts **flashing slowly** (a 1 s opacity
blink) once less than **15% of RAM is free**, and the disk-space indicator
flashes the same way when **under 5% free space** remains on a monitored
filesystem. Only the free-space readout (value + unit) of the affected
filesystem blinks — the live IO activity % shown next to it stays steady. The
blink stops and the indicator returns to full opacity as soon as the resource
recovers. The patch is applied by
`rm-monitor patch-flash <extension-dir>`; thresholds, blink speed, and the
dim-phase opacity (128/255 by default) are baked in at patch time via
`--ram-free-percent`, `--disk-free-percent`, `--interval-ms`, and
`--dim-opacity`. Re-running the patcher on an already-patched extension
upgrades the injected controller in place.

## Component selection

```bash
bash install.sh                 # interactive component selection (TTY), else defaults
bash install.sh --default       # install all default-on components, no prompts
bash install.sh --all           # install every component, no prompts
bash install.sh --select a,b    # install exactly these component ids
bash install.sh --list-components  # print: id<TAB>label<TAB>default
bash install.sh --list-configurable-components
bash install.sh --list-select-configure-components
bash install.sh --list-component-config-values
bash install.sh --configure-component ID
bash install.sh --export-selection
bash install.sh --detect
bash install.sh --reconfigure a,b
bash install.sh --uninstall a,b
```

Flags that never wipe the installed extension tree: `--list-*`, `--detect`,
`--help`, `--reconfigure`, and `--uninstall`. `--configure-component` and
`--export-selection` also skip core re-extract, but they require the full
`linux_installation_scripts_functions` framework (standalone fallback exits 1).
Unknown or empty `--select` aborts **before** core re-extract. Fresh install
modes (`--default`, `--all`, `--select` with valid ids, interactive) always
re-run `install_resource_monitor_core`, which re-extracts a clean Resource
Monitor zip so deselected source patches revert.

The Resource Monitor extension is the mandatory core (`install_resource_monitor_core`
runs before component selection on fresh installs). Optional default-on components:

| Component id | Description | Default |
|---|---|---|
| `rm_refresh_interval` | Update time (100–2000 ms) | on, 500 ms |
| `rm_gradient_colors` | Gradient indicator colors | on |
| `rm_vram` | GPU VRAM display (no brackets) | on |
| `rm_per_disk` | Per-disk display | on |
| `rm_panel_spacing` | Panel spacing (stable/compact) | on, stable |
| `rm_hide_eth_icon` | Hide ethernet icon (keep Mbps) | on |
| `rm_process_popup` | Top-users popup (left-click) | on, 10 min |
| `rm_low_resource_flash` | Low-resource flashing (RAM < 15% free, disk < 5% free) | on |
| `window_rules` | App window-rules (Wayland install; X11 skip marker) | off |

## Troubleshooting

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

If GNOME Shell does not show the updated indicator immediately, use the X11
Alt+F2 `r` reload or, on Wayland, log out and back in. Do not reload GNOME
Shell extensions from an active Wayland session via destructive shortcuts.

If left-click opens the popup once and then stops responding, the installed
`extension.js` predates the `vfunc_event` toggle fix: `PanelMenu.Button` and
`_clickManager` each toggled the menu for the same click, so the two cancelled
out as soon as the menu had rows. Re-run `bash install.sh` (or
`./dist/rm-monitor patch-process-popup "$EXT/extension.js"`) and reload the
Shell.

### Top-users window

Left-click opens a popup listing the top process users of every panel
metric — CPU, RAM, disk IO, network, GPU and VRAM. The default window is the
past 10 minutes.

Every row has two columns:

| Column | Meaning |
|---|---|
| `now` | Live reading, refreshed every second for as long as the popup stays open — the value the rows are ranked by |
| `avg` | That process's mean over the rolling window |

Rows are ranked by `now`, so each section names the processes using the metric
at this moment, including one that just started and has no history yet. A
process that goes idle drops off its section, and `avg` reports what the
processes currently listed have been averaging. Because the ranking changes on
every tick, the rows are fixed slots whose text is rewritten in place — the
popup never rebuilds menu items under the pointer.

Each section is five rows tall by default and stays that tall. Anything with a
reading above zero is listed, down to the smallest byte, but the spare rows of
a quiet metric are left blank rather than removed: unplug the ethernet cable
and the Network section holds its space instead of collapsing and dragging
every section below it up the screen. A section with nothing running at all
says `No activity.` in its first row.

`TBM_ROWS` changes how many rows every section gets (1–20), and a
per-metric variable overrides it for one section:

| Variable | Section |
|---|---|
| `TBM_ROWS` | all sections, unless overridden below |
| `TBM_ROWS_CPU` | CPU |
| `TBM_ROWS_RAM` | RAM |
| `TBM_ROWS_DISK` | Disk usage |
| `TBM_ROWS_NET` | Network |
| `TBM_ROWS_GPU` | GPU usage |
| `TBM_ROWS_VRAM` | GPU VRAM |

Setting `TBM_ROWS=10 TBM_ROWS_VRAM=2` gives every section ten rows and
the VRAM section two.

Like `TBM_LIVE_MS` these are read whenever the popup opens, so exporting
them into the desktop session retunes the next popup without re-patching. An
unset, empty, unparsable or out-of-range value falls back to the global value
and then to 5, so a typo can never produce a section with no rows in it.

The live sampler only exists between opening and closing the popup, and
deliberately does not feed the rolling averages — otherwise leaving the popup
open would bias every average towards that period. It sweeps every process
(~10 ms for ~700, handed out in ~2 ms slices between frames) because a
newcomer has no history to be found by. `now` for GPU, VRAM and network
refreshes as fast as `nvidia-smi` and `ss` return, which may be slower than
the live tick.

The popup ticks at its own rate, on purpose: the bar shows two numbers in
place and can flick along at its `refreshtime`, while a whole re-ranked table
at that speed is unreadable. `TBM_LIVE_MS` sets the popup's live-column
interval in milliseconds (100–60000, default 1000). Like `TBM` it is read
live — exporting it into the desktop session retunes the next popup without
re-patching — and it never touches how fast the bar itself refreshes.

`TBM` is this repository's short prefix (**T**ask**B**ar **M**onitor) and
carries the window in minutes (1–1440):

```sh
TBM=120 bash install.sh          # seed a clean install with 2 hours
bash install.sh --configure-component rm_process_popup   # typeable prompt
```

The selection is persisted to
`~/.config/taskbar-system-status-monitor/top-users-window-minutes`, so later
runs keep it without re-passing the variable. The value is baked into
`extension.js` and also re-read live from the environment, so exporting
`TBM` into the desktop session changes the window without re-patching.
Sampling is bounded: the popup keeps per-minute buckets, so a long window
costs memory proportional to the window, not to uptime.

## FAQ

### Do I need sudo to install it?

No. Run `bash install.sh` for the user-level setup. Without root, the installer
reports any missing system packages it could not install; run
`sudo bash install.sh` only if you want it to install those packages through
apt.

### Which Ubuntu and GNOME Shell versions are tested?

Ubuntu 24.04 LTS with GNOME Shell 46 is the tested platform. Other Ubuntu
versions, distributions, and GNOME Shell major versions are best-effort.

### How do I list the available components?

Run `bash install.sh --list-components`. It prints each component ID, label,
and default selection without starting an installation.

### How do I install only selected components?

Pass comma-separated IDs from `--list-components`, for example
`bash install.sh --select rm_vram,rm_process_popup`. A fresh install still
installs the mandatory Resource Monitor core before applying the selected
components.

You can repeat `bash install.sh --select rm_process_popup,rm_low_resource_flash`
without duplicating either cleanup hook. On a disposable GNOME guest,
`bash tests/check_vm_popup_repeat.sh` verifies both hooks after two runs.

### What does `--reconfigure` do?

It idempotently reapplies configuration for the selected component IDs without
wiping the installed extension tree. For example,
`bash install.sh --reconfigure rm_refresh_interval,rm_vram` re-applies those
components' settings and patches.

## Extended Features

This repo also manages the Wayland **Window Rules Extension**
(`app-rules@local`). Desktop-wide behaviors such as Dash-to-Panel, PWA icons,
and auto-move-windows live in other repositories when used as part of a larger
desktop setup.

## Disclaimer

This software is provided under the MIT License on an **“as is”** basis, without
warranties of any kind. To the maximum extent permitted by applicable law, the
authors and copyright holders shall not be liable for any claims, damages,
losses, or other liability arising from the use of this software.

You are solely responsible for determining whether this software is suitable,
safe, lawful, and appropriate for your intended use. Unless explicitly stated
otherwise, this project is general-purpose software and is not designed,
tested, certified, or approved for safety-critical, medical, automotive,
aviation, industrial-control, life-support, cybersecurity-critical,
financial-critical, or other high-risk use cases.

The authors and copyright holders make no guarantees regarding security,
reliability, availability, correctness, compliance, non-infringement, or
fitness for any particular purpose — including on platforms other than the
tested Ubuntu 24.04 LTS / GNOME Shell 46 combination above.

This notice is intended to clarify the nature of the project and does not
impose additional restrictions beyond the MIT License.

## Independent public setup entrypoint

Use one installer action per invocation, with its documented operands. Missing
or extra operands (for example `--default --unknown`) are rejected before any
build, download or desktop changes. Run `python3 tests/check_argument_arity.py`
to verify this behavior with isolated homes and blocked external effects.

This project's root `install.sh` is also used by the public `mt_stack` hub from
a separate checkout. The installer carries its required MIT menu/runtime support
in `.installer-support/`, so a standalone install needs no private framework
repository, private credentials, populated framework cache or hub checkout.
Keep that directory with the source when installing from an archive.

```bash
bash install.sh --list-components
bash install.sh --export-selection
bash install.sh
```

The existing component interface and options documented above remain available;
`ISC_FUNCTIONS_DIR` is an explicit support override. Run
`python3 tests/check_standalone_public.py` to check discovery and selection JSON
with downloads blocked. Runtime extension source is unchanged by this installer
support migration. The standalone support is available on the public default branch.

## Ubuntu VM installer verification

VM verification on Ubuntu 24.04.5 / GNOME 46 X11 covered repeated standalone
and hub installation, live CPU/RAM/disk metrics and the process popup. Cancelling
the component menu leaves the installation unchanged. Accepting an unchanged
menu preserves existing optional patches; selecting a component reapplies it.
Fresh interactive installation creates the core after menu acceptance. Explicit
batch installation retains its documented core replacement behavior.
Selection export preserves earlier redirected output.

```bash
bash scripts/check.sh
python3 tests/check_export_stream.py
python3 tests/check_menu_cancel.py
# In a disposable VM after installing the default monitor components:
MT_STACK_VM_TEST=1 python3 tests/check_vm_menu_preserves.py
```

## Installer lifecycle

Run these commands from this checkout. The component IDs printed by discovery
are the same IDs used by the terminal menu and programmatic actions.

| Command | Behavior |
| --- | --- |
| `bash install.sh` | Open component selection on a terminal; use the default/config selection otherwise. |
| `bash install.sh --help` | Show accepted options (`-h` is equivalent). |
| `bash install.sh --list-components` | Print component IDs, labels and defaults. |
| `bash install.sh --default` | Apply default-on components. |
| `bash install.sh --all` | Apply every component. |
| `bash install.sh --select ID,...` | Apply exactly the named components. |
| `bash install.sh --reconfigure ID,...` | Reapply those components through the same install operations. |
| `bash install.sh --uninstall ID,...` | Run the selected removal operations. |
| `bash install.sh --detect` | Print `ID<TAB>installed` or `ID<TAB>absent`. |
| `bash install.sh --export-selection` | Print selection JSON without applying it. |

The shared interface also accepts `--config NAME` (an installation JSON name
or path) and `--auth` (explicit permission for authenticated component actions).
`--config=NAME`, `--select=ID,...`, `--reconfigure=ID,...`,
`--uninstall=ID,...` and `--configure-component=ID` are equivalent forms.
Advanced discovery is available through `--list-configurable-components`,
`--list-select-configure-components` and `--list-component-config-values`;
`--configure-component ID` opens an available nested screen. Atomic owners
return empty advanced listings and reject unavailable nested configuration.

Explicit `--select ""` selects no optional components; a defined mandatory core
or installation preflight still runs. `--uninstall ""` is a no-op. Unknown or
duplicate IDs, missing operands and conflicting modes reject before component
installation/removal. Help, discovery, detection and export perform no installation.
Cancelling the component menu performs no install/removal. Configuration screens
may save their own settings when explicitly accepted.

The shared terminal screen uses arrows to move, Space to toggle, Enter to
apply and `q`/Escape to cancel; installed components support `u` for removal.
A right-arrow detail action appears where the owner provides configuration.
Removal-only selections skip core installation.

The licensed `.installer-support/` package is generated by
`linux_installation_scripts_functions`; `manifest.json` records provenance and
SHA-256 hashes, and `LICENSE.md` retains the MIT grant. It is a shared library
subset, not an application checkout. The default bootstrap requires no private
download or sibling repository. Explicit `ISC_COMPONENT_LIB_DIR` /
`ISC_FUNCTIONS_DIR` overrides remain available for development and the old setup
chain. Regenerate support from its owner rather than editing copies. Bash and
Python 3 are needed for this library; project build/runtime requirements above
still apply.

For example, inspect IDs first, then use the same ID with either interface:

```bash
bash install.sh --list-components
bash install.sh --select rm_refresh_interval
bash install.sh --detect
bash install.sh --uninstall rm_refresh_interval
```
