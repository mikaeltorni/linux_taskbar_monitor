//! JavaScript snippet constants and the methods-block renderer for the
//! process-popup patch.

use super::template::METHODS_TEMPLATE;

pub(crate) const METHODS_START: &str =
    "    // ── Process popup: top resource users per metric over a rolling window ──";

/// Marker text carried inside [`METHODS_START`]. `lib/lifecycle.sh` greps the
/// installed `extension.js` for exactly this string, so the unit test below
/// pins the two together.
#[cfg(test)]
pub(crate) const MARKER: &str =
    "Process popup: top resource users per metric over a rolling window";

/// Block header written by the first generation of this patcher, which showed
/// a single instantaneous CPU/RAM list. Located so an installed tree upgrades
/// in place instead of gaining a second, duplicated block.
pub(crate) const LEGACY_METHODS_START: &str =
    "    // ── Process popup: total CPU/RAM aggregated per process name ──";

pub(crate) const PANEL_MENU_IMPORT: &str =
    r#"import * as PanelMenu from "resource:///org/gnome/shell/ui/panelMenu.js";"#;

pub(crate) const POPUP_MENU_IMPORT: &str =
    r#"import * as PopupMenu from "resource:///org/gnome/shell/ui/popupMenu.js";"#;

pub(crate) const CLICK_MANAGER_ANCHOR: &str = "    _clickManager(actor, event) {";

/// Default rolling window, in minutes, baked into a fresh patch.
pub const DEFAULT_WINDOW_MINUTES: u32 = 10;

/// Largest window the injected JavaScript accepts, mirrored by the `U2TSSM`
/// bounds check inside [`METHODS_TEMPLATE`] so both reject the same values.
pub const MAX_WINDOW_MINUTES: u32 = 1440;

/// Placeholder replaced by the configured window before injection.
pub(crate) const WINDOW_PLACEHOLDER: &str = "__TOP_WINDOW_MINUTES__";

/// Render [`METHODS_TEMPLATE`] with the rolling window baked in.
///
/// # Parameters
/// - `window_minutes`: Trailing window the popup ranks processes over.
pub(crate) fn methods(window_minutes: u32) -> String {
    METHODS_TEMPLATE.replace(WINDOW_PLACEHOLDER, &window_minutes.to_string())
}

pub(crate) const OLD_CLICK: &str = r#"        case 1: // Left-click
          this._launchPrimaryAction();"#;

pub(crate) const NEW_CLICK: &str = r#"        case 1: // Left-click
          // vfunc_event above already toggled the process popup for this very
          // event. Toggling again here would cancel it out and leave the panel
          // button looking dead, so only swallow the click (which also keeps
          // the upstream _launchPrimaryAction from running)."#;

/// First-generation rewrite that toggled the popup a second time per click.
/// Re-running the patcher over an already-installed tree must upgrade it.
pub(crate) const LEGACY_CLICK: &str = r#"        case 1: // Left-click
          // Show per-process CPU/RAM data instead of launching the task manager.
          this._toggleProcessMenu();"#;

pub(crate) const OLD_KEY: &str = r#"        case Clutter.KEY_space:
          this._launchPrimaryAction();"#;

pub(crate) const NEW_KEY: &str = r#"        case Clutter.KEY_space:
          // Keyboard activation mirrors left-click: show the process popup.
          this._toggleProcessMenu();"#;

pub(crate) const OLD_TOOLTIP: &str = r#"_("Left-click launches the configured action.")"#;

pub(crate) const NEW_TOOLTIP: &str =
    r#"_("Left-click shows the top process users of each metric.")"#;

/// Tooltip written by the first generation of this patcher.
pub(crate) const LEGACY_TOOLTIP: &str = r#"_("Left-click shows per-process CPU and RAM usage.")"#;

// ── Sampler lifecycle hooks ──────────────────────────────────────────────────
// The popup needs history from the moment the extension loads, so the sampler
// starts in `_init` rather than on first click. `_refreshHandler();` also
// appears in `_refreshTimeChanged`, so the `_setupAccessibility` tail is what
// pins these snippets to the constructor.

pub(crate) const OLD_INIT_TAIL: &str = r#"      this._refreshHandler();
    }

    _setupAccessibility() {"#;

pub(crate) const NEW_INIT_TAIL: &str = r#"      this._refreshHandler();

      // Collect top-process history from load, not from the first click.
      this._topUsersStart();
    }

    _setupAccessibility() {"#;

pub(crate) const OLD_DESTROY_HEAD: &str = r#"    destroy() {
      this._destroyed = true;

      if (this._mainTimer) {"#;

pub(crate) const NEW_DESTROY_HEAD: &str = r#"    destroy() {
      this._destroyed = true;

      this._topUsersStop();

      if (this._mainTimer) {"#;
