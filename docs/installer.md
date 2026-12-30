# GNOME system monitor installer reference

[Back to the README](../README.md)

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

## Installation

```bash
bash install.sh                 # user-level; apt steps skipped and reported
sudo bash install.sh            # also apt-installs missing packages (e.g. cargo)
```

The installer builds `dist/rm-monitor` on demand (local cargo, apt `cargo`, or
container), downloads Resource Monitor, applies patches, and writes GSettings.
If the shared component framework is missing, the built-in fallback still applies
all default-on components. A sudo install stages patches for the desktop user.
The tracked Rust dependencies support the Ubuntu 24.04 `cargo`/`rustc` 1.75
packages; builds use `Cargo.lock` without changing dependency versions.
Core install requires a running `gnome-shell` whose version can be parsed: that
value is pinned into `metadata.json` (version `9999`) so extensions.gnome.org
cannot overwrite local patches on reload. Extract, refresh patch, and metadata
pin run in a staging directory first; the live extension tree is replaced only
after those steps succeed, so a patch/pin failure leaves a previous install
intact. Later GSettings/enable failures can still leave a freshly published
tree that needs a re-run.

After installation, log out and back in before testing the extension changes.
On X11, you can also use the audible reload helper described in the
[quickstart](../README.md#ubuntu-gnome-system-monitor-quickstart) if it is installed.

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
`linux_installation_scripts_functions` framework (included in `.installer-support/`; the built-in fallback exits 1).
Unknown IDs abort before installation. After you confirm a menu selection or run
`--default`, `--all` or `--select`, the installer extracts a clean Resource Monitor
copy and applies the selected features. Omitted source patches disappear.

Detection checks the extension metadata, required JavaScript files, schema XML
and compiled schemas before checking each monitor feature. Window rules are
independent. If the core is incomplete, `--reconfigure` uses each requested
component’s installation receipt to confirm that it was previously installed.
It downloads and verifies the archive, restores missing files and replaces
empty required files without resetting desktop settings. Include any features
whose patched files were lost. Without receipts, use `--select` with the full
set of features you want to keep.

The Resource Monitor extension is the mandatory core. Optional default-on components:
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

## Remove a feature or the whole project

`--uninstall` works only for these components:

- `rm_refresh_interval` returns to an update every 2 seconds.
- `window_rules` removes the separate window-rules extension.

Every other component changes the monitor's own files, so `--uninstall` stops
with an error for it. Install again with only the components you want to keep:

```bash
bash install.sh --select rm_refresh_interval,rm_vram,rm_per_disk
```

To remove the whole monitor and its saved choices:

```bash
bash install.sh --uninstall window_rules   # only if you installed it
gnome-extensions disable Resource_Monitor@Ory0n
gnome-extensions uninstall Resource_Monitor@Ory0n
rm -r ~/.config/taskbar-system-status-monitor
```

Log out and back in afterwards. A small settings description stays in
`~/.local/share/glib-2.0/schemas` and has no effect without the extension. Ubuntu
packages installed with `sudo` also stay.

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
with downloads blocked. 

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

This repository is **fully standalone**: `bash install.sh` is enough. The bundled
`.installer-support/` directory provides the interactive component menu and
config export. If it is missing, the installer looks for a local
`linux_installation_scripts_functions` checkout, then uses a built-in
fallback that still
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

**Repository identity:** the GitHub repository, local checkout, installer
`ISC_REPO_NAME`, installation-config `repo` field, and master orchestrator
entry all use `linux_taskbar_monitor`. Existing clones can update their
`origin` URL to `https://github.com/mikaeltorni/linux_taskbar_monitor.git`.

## Extended Features

This repo also manages the Wayland **Window Rules Extension**
(`app-rules@local`). It can open chosen apps on a
fixed workspace or show them on every workspace. It starts with no rules. With
the monitor already installed, run `bash install.sh --reconfigure window_rules`
on Wayland to add it. Do not use `--select window_rules` alone, because that
reinstalls the monitor without its other features. Then edit the `RULES` list in
`~/.local/share/gnome-shell/extensions/app-rules@local/extension.js`, following
the examples in that file, then log out and back in. Installing the component
again overwrites your list, so keep a copy. On X11 the installer skips it.

Desktop-wide behaviors such as Dash-to-Panel, PWA icons,
and auto-move-windows live in other repositories when used as part of a larger
desktop setup.
