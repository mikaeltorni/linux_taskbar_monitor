# GNOME system monitor panel features

[Back to the README](../README.md)

## Top-users window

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

## Panel spacing (stable vs compact)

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

## CPU temperature warning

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

## Low-resource flashing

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
