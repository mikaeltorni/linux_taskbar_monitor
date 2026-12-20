//! The `extension.js` process-popup patch: anchor validation plus the five
//! ordered edit steps (import, methods block, click/key rewiring, tooltip,
//! sampler lifecycle hooks).

use super::snippets::*;

#[derive(Debug, thiserror::Error)]
#[allow(clippy::enum_variant_names)] // Missing* names mirror the absent snippet
pub enum ProcessPopupError {
    /// The `PanelMenu` import anchor is missing.
    #[error("ERROR: PanelMenu import not found; upstream layout changed — aborting.")]
    MissingPanelMenuImport,
    /// The `_clickManager` anchor is missing.
    #[error("ERROR: _clickManager not found; upstream layout changed — aborting.")]
    MissingClickManager,
    /// Neither the upstream nor the patched left-click case is present.
    #[error("ERROR: left-click _launchPrimaryAction case not found — aborting.")]
    MissingLeftClickCase,
    /// Neither the upstream nor the patched keyboard case is present.
    #[error("ERROR: keyboard _launchPrimaryAction case not found — aborting.")]
    MissingKeyboardCase,
    /// Neither the upstream nor the patched tooltip string is present.
    #[error("ERROR: process-popup tooltip string not found — aborting.")]
    MissingTooltip,
    /// The `_init` tail that starts the background sampler is missing.
    #[error("ERROR: _init refresh-handler tail not found; upstream layout changed — aborting.")]
    MissingInitHook,
    /// The `destroy` head that stops the background sampler is missing.
    #[error("ERROR: destroy() head not found; upstream layout changed — aborting.")]
    MissingDestroyHook,
    /// The requested rolling window is outside the range the popup accepts.
    #[error("ERROR: --window-minutes must be between 1 and {MAX_WINDOW_MINUTES}.")]
    WindowOutOfRange,
}

/// Add the `PopupMenu` import next to the existing `PanelMenu` import.
///
/// # Arguments
/// - `content`: extension.js source, mutated in place.
///
/// # Returns
/// `Ok(changed)` — whether the import was inserted; `Err` when the `PanelMenu` import is missing.
fn add_popup_menu_import(content: &mut String) -> Result<bool, ProcessPopupError> {
    let mut changed = false;
    // ── 1. PopupMenu import ──────────────────────────────────────────────
    if !content.contains(POPUP_MENU_IMPORT) {
        if !content.contains(PANEL_MENU_IMPORT) {
            return Err(ProcessPopupError::MissingPanelMenuImport);
        }
        *content = content.replacen(
            PANEL_MENU_IMPORT,
            &format!("{PANEL_MENU_IMPORT}\n{POPUP_MENU_IMPORT}"),
            1,
        );
        changed = true;
    }

    Ok(changed)
}

/// Insert (or upgrade in place) the popup-menu methods block before `_clickManager`.
///
/// # Arguments
/// - `content`: extension.js source, mutated in place.
/// - `window_minutes`: trailing sampling window baked into the block.
///
/// # Returns
/// `Ok(changed)` — whether the block was (re-)rendered; `Err` when `_clickManager` is missing.
fn inject_methods_block(
    content: &mut String,
    window_minutes: u32,
) -> Result<bool, ProcessPopupError> {
    let mut changed = false;
    // ── 2. Popup-menu methods, inserted (or upgraded) before _clickManager ─
    // The block is always re-rendered rather than merely presence-checked, so
    // a changed body (or a changed --window-minutes) converges on one re-run
    // instead of leaving a stale mixture behind.
    if !content.contains(CLICK_MANAGER_ANCHOR) {
        return Err(ProcessPopupError::MissingClickManager);
    }

    let rendered = methods(window_minutes);
    let existing = content
        .find(METHODS_START)
        .or_else(|| content.find(LEGACY_METHODS_START));
    match existing {
        Some(start) => {
            let Some(rel_end) = content[start..].find(CLICK_MANAGER_ANCHOR) else {
                return Err(ProcessPopupError::MissingClickManager);
            };
            let end = start + rel_end;
            if content[start..end] != rendered {
                *content = format!("{}{}{}", &content[..start], rendered, &content[end..]);
                changed = true;
            }
        }
        None => {
            *content = content.replacen(
                CLICK_MANAGER_ANCHOR,
                &format!("{rendered}{CLICK_MANAGER_ANCHOR}"),
                1,
            );
            changed = true;
        }
    }

    Ok(changed)
}

/// Rewire left-click and keyboard activation to open the popup.
///
/// # Arguments
/// - `content`: extension.js source, mutated in place.
///
/// # Returns
/// `Ok(changed)` — whether either case was rewritten; `Err` when neither the old nor the new case exists.
fn rewire_click_and_key(content: &mut String) -> Result<bool, ProcessPopupError> {
    let mut changed = false;
    // ── 3. Rewire left-click and keyboard activation ─────────────────────
    if content.contains(OLD_CLICK) {
        *content = content.replacen(OLD_CLICK, NEW_CLICK, 1);
        changed = true;
    } else if content.contains(LEGACY_CLICK) {
        // Upgrade an in-place install that still double-toggles the popup.
        *content = content.replacen(LEGACY_CLICK, NEW_CLICK, 1);
        changed = true;
    } else if !content.contains(NEW_CLICK) {
        return Err(ProcessPopupError::MissingLeftClickCase);
    }

    if content.contains(OLD_KEY) {
        *content = content.replacen(OLD_KEY, NEW_KEY, 1);
        changed = true;
    } else if !content.contains(NEW_KEY) {
        return Err(ProcessPopupError::MissingKeyboardCase);
    }

    Ok(changed)
}

/// Update the accessibility tooltip to describe the popup behavior.
///
/// # Arguments
/// - `content`: extension.js source, mutated in place.
///
/// # Returns
/// `Ok(changed)` — whether the tooltip was rewritten; `Err` when no known tooltip form exists.
fn update_tooltip(content: &mut String) -> Result<bool, ProcessPopupError> {
    let mut changed = false;
    // ── 4. Tooltip describes the new behavior ────────────────────────────
    if content.contains(OLD_TOOLTIP) {
        *content = content.replacen(OLD_TOOLTIP, NEW_TOOLTIP, 1);
        changed = true;
    } else if content.contains(LEGACY_TOOLTIP) {
        *content = content.replacen(LEGACY_TOOLTIP, NEW_TOOLTIP, 1);
        changed = true;
    } else if !content.contains(NEW_TOOLTIP) {
        return Err(ProcessPopupError::MissingTooltip);
    }

    Ok(changed)
}

/// Start the background sampler in `_init` and stop it in `destroy`.
///
/// # Arguments
/// - `content`: extension.js source, mutated in place.
///
/// # Returns
/// `Ok(changed)` — whether a hook was rewritten; `Err` when the init or destroy hook is missing.
fn hook_sampler_lifecycle(content: &mut String) -> Result<bool, ProcessPopupError> {
    let mut changed = false;
    // ── 5. Start and stop the background sampler ─────────────────────────
    if !content.contains(NEW_INIT_TAIL) {
        if !content.contains(OLD_INIT_TAIL) {
            return Err(ProcessPopupError::MissingInitHook);
        }
        *content = content.replacen(OLD_INIT_TAIL, NEW_INIT_TAIL, 1);
        changed = true;
    }

    // The low-resource patch inserts cleanup directly after the destroyed flag.
    let flag = "this._destroyed = true;";
    let with_flash = "this._destroyed = true;\n      this._flashStop();";
    let old_flash = OLD_DESTROY_HEAD.replace(flag, with_flash);
    let new_flash = NEW_DESTROY_HEAD.replace(flag, with_flash);
    if !content.contains(NEW_DESTROY_HEAD) && !content.contains(&new_flash) {
        if content.contains(OLD_DESTROY_HEAD) {
            *content = content.replacen(OLD_DESTROY_HEAD, NEW_DESTROY_HEAD, 1);
        } else if content.contains(&old_flash) {
            *content = content.replacen(&old_flash, &new_flash, 1);
        } else {
            return Err(ProcessPopupError::MissingDestroyHook);
        }
        changed = true;
    }

    Ok(changed)
}

/// Apply every process-popup edit to `extension.js` content.
///
/// Parameters: content - extension.js source, window_minutes - trailing sampling window.
/// Returns: patched source and change flag, or an invalid window or missing anchor error.
pub fn patch_extension_js(
    content: &str,
    window_minutes: u32,
) -> Result<(String, bool), ProcessPopupError> {
    eprintln!("content={content}, window_minutes={window_minutes}");
    if window_minutes == 0 || window_minutes > MAX_WINDOW_MINUTES {
        return Err(ProcessPopupError::WindowOutOfRange);
    }

    let mut content = content.to_string();
    let mut changed = false;

    changed |= add_popup_menu_import(&mut content)?;
    changed |= inject_methods_block(&mut content, window_minutes)?;
    changed |= rewire_click_and_key(&mut content)?;
    changed |= update_tooltip(&mut content)?;
    changed |= hook_sampler_lifecycle(&mut content)?;

    eprintln!("Ok(({content}, {changed}))");
    Ok((content, changed))
}
