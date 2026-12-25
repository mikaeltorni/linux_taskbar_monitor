# rm-monitor command reference

[Back to the README](../README.md)

`rm-monitor` is the small Rust program the installer uses to change the Resource Monitor extension. You do not normally need to run it yourself.

## Subcommands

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
| `patch-cpu-heat` | CPU temperature near the limit; `--margin N` (5) |
| `patch-timer-recovery` | Restart panel timers that stop |
| `install-window-rules <ext-dir>` | Write the Wayland window-rules extension |
| `install-core` | Download, verify, patch, publish and configure the extension |
| `apply-panel-widths` | Reserve or release value widths; `--mode stable\|compact` |
| `apply-refresh-interval` | Refresh interval; `--milliseconds N` (100–2000) |
| `patch-stable-width` | `--mode stable\|compact` reserved widths |

`configure-resource-monitor` flags:

| Flag | Effect |
|---|---|
| `--disk-space-gb` | Free space in GB for the filesystem that holds `/home` (installer default) |
| `--disk-space-perc-home-only` | Used percentage of the filesystem that holds `/home` |
| `--gpu-memory-perc` | GPU memory as used/total % |
| `--schema-dir PATH` | Extension schemas directory (auto-detected when omitted) |

`--disk-space-perc` remains as a hidden legacy alias for `--disk-space-gb`.
Passing `--disk-space-gb` alone does not change `gpumemoryunit`; pass
`--gpu-memory-perc` when you want GPU memory shown as a percentage. The
installer sets `gpumemoryunit` to numeric itself after configure.

## Positional arguments and flags

Beyond the subcommand table above: `patch-extension-metadata <ext-dir>
<shell-version> [pin]`, `patch-process-popup <ext-dir> [--window-minutes N]`,
`patch-flash <ext-dir> [--ram-free-percent N] [--disk-free-percent N]
[--interval-ms N] [--dim-opacity N]`, `patch-stable-width <ext-dir> --mode
stable|compact`, `configure-resource-monitor --schema-dir PATH
[--disk-space-gb | --disk-space-perc-home-only | --gpu-memory-perc]`,
`gsettings-strv append|remove <value>` with `CURRENT=…` in the environment.

