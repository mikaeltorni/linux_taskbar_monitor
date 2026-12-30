# Linux Taskbar Monitor — Ubuntu GNOME System Monitor

This repository is part of [Mt_stack](https://github.com/mikaeltorni/mt_stack), a collection of independent Linux setup projects.

Linux Taskbar Monitor is an Ubuntu GNOME system monitor installer that adds CPU, memory, disk, network, and GPU metrics to the GNOME panel.

It downloads the open-source [Resource Monitor](https://github.com/0ry0n/Resource_Monitor) extension, adds improvements such as color-coded readings and a "top users" popup, and turns on a compact layout. It is for Ubuntu users who want to see what is slowing their computer down without opening a separate app.

[![Last commit](https://img.shields.io/github/last-commit/mikaeltorni/linux_taskbar_monitor)](https://github.com/mikaeltorni/linux_taskbar_monitor/commits/master)
[![Commit activity](https://img.shields.io/github/commit-activity/m/mikaeltorni/linux_taskbar_monitor)](https://github.com/mikaeltorni/linux_taskbar_monitor/graphs/commit-activity)
[![Issues](https://img.shields.io/github/issues/mikaeltorni/linux_taskbar_monitor)](https://github.com/mikaeltorni/linux_taskbar_monitor/issues)

<img width="805" height="50" alt="GNOME top panel displaying compact Resource Monitor system metrics" src="https://github.com/user-attachments/assets/980a757e-333b-420c-9379-ab38b7c7d082" />

[Quickstart](#ubuntu-gnome-system-monitor-quickstart) · [Features](#gnome-system-monitor-features) · [Supported platforms](#supported-platforms) · [Install](#install-the-gnome-panel-system-monitor) · [Usage](#use-the-panel-system-monitor) · [Configuration](#configure-the-gnome-system-monitor) · [Troubleshooting](#troubleshooting) · [FAQ](#faq) · [Documentation](#documentation)

## Ubuntu GNOME system monitor quickstart

Run these commands as your normal user, inside a GNOME session:

```bash
git clone https://github.com/mikaeltorni/linux_taskbar_monitor.git
cd linux_taskbar_monitor
bash install.sh --default
```

Save your work, then log out and back in to load the extension. On X11, if the managed reload helper is installed, you can run `"$HOME/.local/bin/gnome-shell-reload"` instead. It sounds a warning before restarting GNOME Shell. The readings appear on the right side of the panel.

## GNOME system monitor features

- **See everything in one place.** The panel shows CPU, RAM, free space and disk activity for `/home`, Ethernet speed, and GPU and video memory (VRAM) use.
- **Find the program responsible.** Left-click the readings to see which programs use the most of each resource, now and over the last 10 minutes.
- **Spot trouble by color.** Readings change color as use rises.
- **Get low-resource warnings.** RAM flashes below 15% free, and disk space flashes below 5% free.
- **Notice a hot CPU.** The temperature appears only when the processor gets close to its limit.
- **Keep the panel steady.** Fixed-width readings do not jump around as numbers change.

GPU readings need an NVIDIA card and its `nvidia-smi` tool.

## Supported platforms

- **Tested on:** Ubuntu 24.04.5 LTS (x86_64) with GNOME Shell 46 on X11.
- **Not guaranteed elsewhere:** other Ubuntu versions, distributions and GNOME versions may work, but they are untested. The installer changes a specific Resource Monitor release (v27), so try it in a session you can afford to break first.

### Requirements

- `curl`, `unzip` and `glib-compile-schemas` (Ubuntu package `libglib2.0-bin`)
- Rust/Cargo 1.75 or newer to build a small helper, or Docker or Podman
- Network access to download Resource Monitor

No account or key is needed. The installer checks the download against a known SHA-256 checksum before using it.

## Install the GNOME panel system monitor

The [quickstart](#ubuntu-gnome-system-monitor-quickstart) installs all default features. To choose features from a menu, run:

```bash
bash install.sh
```

If the installer reports missing Ubuntu packages, this version also installs them:

```bash
sudo bash install.sh
```

`sudo` is only for those Ubuntu packages (`curl`, `unzip`, `libglib2.0-bin` and `cargo`). The extension itself always goes into your own account.

The project can also be installed through [Mt_stack](https://github.com/mikaeltorni/mt_stack), which offers it alongside related Linux desktop tools.

### Check, update and uninstall the system monitor

```bash
# Check the features and the extension
bash install.sh --detect
gnome-extensions info Resource_Monitor@Ory0n

# Update: get the new files and install again
git pull
bash install.sh --default

# Remove the extension
gnome-extensions disable Resource_Monitor@Ory0n
gnome-extensions uninstall Resource_Monitor@Ory0n
```

Reload GNOME after an update or removal. `--default` applies every default feature again; to keep a smaller set, use `--select` with the features you want. The [installer reference](docs/installer.md#remove-a-feature-or-the-whole-project) shows how to remove everything, including the small leftovers. Your saved choices stay in `~/.config/taskbar-system-status-monitor/`; delete that folder if you want to forget them.

## Use the panel system monitor

Left-click the readings to open the [top-users popup](docs/panel-features.md#top-users-window). The `now` column is live, and `avg` is the average over the chosen time window.

### Installer commands

| Command | What it does |
| --- | --- |
| `bash install.sh` | Open the feature menu; without a terminal, install the defaults |
| `bash install.sh --default` / `--all` | Install default or all components without questions |
| `bash install.sh --select a,b` | Install the monitor with only the named components |
| `bash install.sh --reconfigure a,b` | Apply the named components' settings again |
| `bash install.sh --configure-component ID` | Change one component's setting by answering a prompt |
| `bash install.sh --uninstall a,b` | Reset `rm_refresh_interval` or remove `window_rules`. To drop any other feature, run `--select` again without it |
| `bash install.sh --list-components` | List component names |
| `bash install.sh --detect` | Show which components are installed |
| `bash install.sh --help` | Show usage |

### System monitor components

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

See the [installer reference](docs/installer.md) for every option and the [`rm-monitor` command reference](docs/rm-monitor.md) for the helper program.

## Configure the GNOME system monitor

Three settings have their own prompts:

```bash
bash install.sh --configure-component rm_refresh_interval
bash install.sh --configure-component rm_panel_spacing
bash install.sh --configure-component rm_process_popup
```

### System monitor environment variables

| Variable | Default | What it does |
| --- | --- | --- |
| `TBM_REFRESH_INTERVAL_MS` | `500` | Time between panel updates in milliseconds, 100–2000 |
| `TBM_SPACING_MODE` | `stable` | `stable` keeps fixed widths; `compact` uses less space |
| `TBM` | `10` | Popup averaging window in minutes, 1–1440 |
| `TBM_ROWS` | `5` | Programs listed in each popup section, 1–20 |
| `TBM_LIVE_MS` | `1000` | Time between popup updates in milliseconds, 100–60000 |
| `TBM_CPU_TEMP_MARGIN_C` | `5` | Show the CPU temperature this many °C below its limit, 0–999 |

The first three set the starting value on a new install. A choice already saved in `~/.config/taskbar-system-status-monitor/` takes priority, so use the prompts above to change it later. `TBM_ROWS` and `TBM_LIVE_MS` are read by GNOME Shell itself, so they must be set for your whole desktop session, not only in a terminal.

For example, show the CPU temperature earlier:

```bash
TBM_CPU_TEMP_MARGIN_C=30 bash install.sh --default
```

To set a popup variable for the whole session, add a line such as `TBM_ROWS=10` to `~/.config/environment.d/taskbar-monitor.conf`, then log out and back in. The [configuration reference](docs/configuration.md#environment-variables) lists the per-section variables.

### System monitor GSettings keys

Resource Monitor keeps its settings in GSettings, GNOME's settings store. These are the ones you are most likely to change:

| Key | Installed value | What it does |
| --- | --- | --- |
| `refreshtime` | `0.5` | Seconds between panel updates |
| `extensionposition` | `right` | Side of the panel |
| `iconsstatus` | `true` | Show icons beside the readings |
| `netunit` | `bits` | Show network speed in bits instead of bytes |
| `itemsposition` | CPU, RAM, disk activity, disk space, Wi-Fi, GPU, Ethernet | Order of the readings |

Open the extension's own settings window with `gnome-extensions prefs Resource_Monitor@Ory0n`, or use a command:

```bash
EXT="$HOME/.local/share/gnome-shell/extensions/Resource_Monitor@Ory0n"
gsettings --schemadir "$EXT/schemas" set org.gnome.shell.extensions.resource-monitor extensionposition 'left'
```

A full install writes the installer's values again. The [configuration reference](docs/configuration.md) lists every variable and key.

## Troubleshooting

- **No readings in the panel:** reload GNOME as described in the quickstart, then run `gnome-extensions info Resource_Monitor@Ory0n`.
- **Readings freeze or show `--`:** wait about two minutes. The panel restarts its own stopped timers. If it stays frozen, run `bash install.sh` again and reload GNOME.
- **Disk icon without a value:** run `bash install.sh` again. Older versions lost the disk choice when you opened the monitor's preferences.
- **Missing `curl`, `unzip` or `glib-compile-schemas`:** run `sudo bash install.sh`, or install the packages yourself.
- **The helper cannot be built:** install Cargo with `sudo apt install cargo`, or install Docker or Podman. If a container build fails, fix the reported error and retry. The previous helper stays in place.
- **No GPU readings:** check that `nvidia-smi -L` lists your card.
- **"refusing to rewrite list":** run the installer from a terminal inside your desktop session. This often happens over SSH.

The [troubleshooting guide](docs/troubleshooting.md) has more detail.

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
`bash install.sh --select rm_vram,rm_process_popup`. Each selection removes omitted source patches and
reinstalls the mandatory Resource Monitor core before applying the selected
components.

You can repeat `bash install.sh --select rm_process_popup,rm_low_resource_flash`
without duplicating either cleanup hook. On a disposable GNOME guest,
`bash tests/check_vm_popup_repeat.sh` verifies both hooks after two runs.

### What does `--reconfigure` do?

It idempotently reapplies configuration for the selected component IDs without
wiping the installed extension tree. For example,
`bash install.sh --reconfigure rm_refresh_interval,rm_vram` re-applies those
components' settings and patches.

If required extension code or schemas are missing or empty, `--detect` reports
the monitor components as absent. Reconfigure a previously installed component
to recover missing files while preserving intact patches. If the missing file
itself contained optional patches, include those components in the command.

## Documentation

- [Panel features: popup, spacing and warnings](docs/panel-features.md)
- [Configuration reference](docs/configuration.md)
- [Installer reference](docs/installer.md)
- [`rm-monitor` command reference](docs/rm-monitor.md)
- [Troubleshooting](docs/troubleshooting.md)
- [Development and testing](docs/development.md)

To contribute, read [AGENTS.md](AGENTS.md) and run `bash scripts/check.sh` before sending a change. Report problems in the [issue tracker](https://github.com/mikaeltorni/linux_taskbar_monitor/issues).

## Related GNOME taskbar projects

- [Linux Taskbar Window Count](https://github.com/mikaeltorni/linux_taskbar_window_count) adds per-app window badges to the dock.
- [Linux Automatic Window Tiling](https://github.com/mikaeltorni/linux_automatic_window_tiling) arranges windows with a shortcut.

## License and disclaimer

This repository uses the [MIT license](LICENSE.md). Resource Monitor is developed by [0ry0n](https://github.com/0ry0n/Resource_Monitor) under GPL-3.0, and the installed extension stays under that license. The software is provided "as is", without warranty, and is not designed for safety-critical or other high-risk use. Read the [full disclaimer](docs/disclaimer.md).
