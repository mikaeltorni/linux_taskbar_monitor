//! Replace the left-click "launch the configured action" behavior with an
//! in-panel popup listing the top process users of each panel metric.
//!
//! Upstream always spawns the `leftclickstatus` command on left-click and
//! offers no GSetting to change that, so this source patch:
//!
//! 1. Adds the `PopupMenu` import next to the existing `PanelMenu` import.
//! 2. Injects a marker-guarded block before `_clickManager` holding the click
//!    handling, a background sampler, and the menu renderer. The sampler keeps
//!    a rolling per-process-name history — CPU and RAM and disk IO from
//!    `/proc`, network from `ss -tnpHi`, GPU load and VRAM from
//!    `nvidia-smi pmon` — and each popup section names the processes that used
//!    the most of one metric across the trailing window (default 10 minutes).
//! 3. Rewires the Enter/Space key activation to open the popup and drops the
//!    left-click `_launchPrimaryAction` call from `_clickManager`.
//! 4. Updates the accessibility tooltip to describe the new behavior.
//! 5. Starts the sampler in `_init` and stops it in `destroy`, so history
//!    exists before the first click and no GLib source outlives the extension.
//!
//! The window is baked in by `--window-minutes` and can be overridden live by
//! the `U2TSSM` environment variable (this repository's initials), so
//! `U2TSSM=10` means "rank by the last 10 minutes". The open popup's own
//! live-column tick rate is a separate setting — 1000 ms by default, overridden
//! by `U2TSSM_LIVE_MS` — and never changes how fast the panel bar refreshes.
//!
//! `vfunc_event` is the single toggle owner on purpose. `PanelMenu.Button`
//! toggles `this.menu` for every `BUTTON_PRESS` before the `button-press-event`
//! handler (`_clickManager`) runs, so an earlier revision toggled twice per
//! click: the base class opened the already-populated menu and `_clickManager`
//! immediately closed it again. The popup therefore worked exactly once per
//! Shell process and then silently ignored every click. The override toggles
//! once, only for button 1 / touch, and fills the menu *before* opening it
//! because `PopupMenu.open()` returns early on an empty menu.
//!
//! The edits are idempotent (guarded by marker comments) and fail fast when the
//! expected upstream snippets are absent.

mod patch;
mod run;
mod snippets;
mod template;
#[cfg(test)]
mod tests;

pub use run::run;
pub use snippets::DEFAULT_WINDOW_MINUTES;
