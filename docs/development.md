# Developing Linux Taskbar Monitor

[Back to the README](../README.md)

## Technology Stack

- Bash `install.sh` for GNOME Shell integration and the shared component menu.
- Rust `rm-monitor` CLI (Cargo) for every patch, GSettings helper, and GPU/disk
  discovery step — no Node.js or Python runtime required at install time.
- Optional Docker/Podman Rust image when local `cargo` is unavailable
  (`scripts/build_rm_monitor.sh`).

## Project Structure

- `install.sh` — downloads, patches, configures, and enables Resource Monitor.
- `src/` — Rust sources for the `rm-monitor` CLI (see `rm-monitor --help`).
- `scripts/build_rm_monitor.sh` — build into `dist/rm-monitor` (cargo or container).
  The script can reuse a fresh release target only when both Cargo and container engines are absent. A failed build or copy leaves the previous helper intact.
  Local Cargo builds honor `CARGO_TARGET_DIR` and copy the resulting executable into `dist/`.
- `lib/` — Bash installer modules (extension install, patch wrappers, lifecycle,
  and `standalone_component_fallback.sh` when the shared framework is missing).
- `installer/components.sh` — selectable component manifest for the shared menu.
- `installation_configs/` — default/empty selection snapshots for the orchestrator.
- `tests/` — installer contract tests; patch behavior is covered by `cargo test`.

## Development Workflow

`bash scripts/check.sh` runs the full local/CI gate in order and exits 1 at
the first failure: (1) `cargo fmt --all -- --check`, (2) `cargo clippy
--locked --all-targets -- -D warnings`, (3) `cargo test --locked`,
(4) `bash -n` on every shell script, (5) `python3 -m pytest tests -q`,
(6) `bash tests/test_lifecycle.sh` (component detect lifecycle regressions),
(7) the framework override and window-rules tests, and (8) the colour, CPU heat
and timer recovery tests when `gjs` is installed.
The individual Python checks (`tests/check_argument_arity.py`,
`check_standalone_public.py`, `check_export_stream.py`, `check_menu_cancel.py`,
`check_vm_menu_preserves.py` with `MT_STACK_VM_TEST=1`) are covered by the
pytest step.

```bash
# Full local / CI gate (fmt, clippy, cargo test, bash -n, pytest, lifecycle)
bash scripts/check.sh

# Test the injected colour functions (requires gjs)
bash tests/test_gradient_colors.sh

# Test the installed warning logic with simulated readings (requires gjs)
bash tests/test_cpu_heat.sh

# Test that stopped panel timers are restarted (requires gjs)
bash tests/test_timer_recovery.sh

# Build the helper CLI when iterating on patchers
bash scripts/build_rm_monitor.sh

# Installer surface smoke (after a successful check)
./install.sh --list-components
./install.sh --list-configurable-components
./install.sh --detect
```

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
