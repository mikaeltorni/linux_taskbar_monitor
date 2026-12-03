//! Patch slow low-resource flashing into the Resource Monitor panel indicators.
//!
//! Two files are touched:
//!
//! - `extension.js`: a flash-controller method block is injected into the
//!   indicator class, `_applyMemoryDisplay` learns to blink the RAM label while
//!   free RAM stays below the patched threshold, and `destroy()` learns to stop
//!   the blink timer.
//! - `services/refreshers.js`: `refreshRamValue` passes the RAM value label as
//!   `flashLabel`, and `refreshDiskSpaceValue` reports every monitored
//!   filesystem's free bytes so the controller can blink the disk-space box
//!   when any of them drops below the patched threshold.
//!
//! The blink is a single `GLib.timeout_add` half-period toggle of the actor's
//! opacity (slow flash), started lazily when the first indicator registers as
//! low and stopped when none remain. Idempotent: a second run that already sees
//! the support marker succeeds without rewriting the files. Missing anchors exit
//! non-zero (unsupported extension version).

use std::fs;
use std::path::Path;

use thiserror::Error;

use crate::logging;
use crate::patch_text::{replace_known_snippet, write_atomic_batch, PatchTargetMissing};

/// Default free-RAM percent below which the RAM indicator starts flashing.
pub const DEFAULT_RAM_FREE_PERCENT: u32 = 15;

/// Default free-space percent below which the disk-space indicator starts flashing.
pub const DEFAULT_DISK_FREE_PERCENT: u32 = 5;

/// Default blink half-period in milliseconds (a slow flash).
pub const DEFAULT_FLASH_INTERVAL_MS: u32 = 1000;

/// First line of the injected method block; proves the patch is already applied.
pub const SUPPORT_MARKER: &str =
    "// ── Low-resource flash support (patched by rm-monitor patch-flash) ──";

/// Upstream `_notifyMemoryAlert` method; the flash-controller block is injected
/// directly before it, so this anchor doubles as the injection point.
const NOTIFY_ANCHOR: &str = r#"    _notifyMemoryAlert(title, message) {
      Main.notify(title, message);
    }"#;

/// Upstream tail of `_applyMemoryDisplay`; the RAM flash hook is appended before
/// its closing brace.
const MEMORY_DISPLAY_TAIL: &str = r#"      } else {
        setAlertActive(false);
      }

      valueLabel.style = this._getUsageColor(display.value, colors);
      valueLabel.text = `${this._getValueFixed(display.value)}`;
      unitLabel.text = display.unit;
    }"#;

/// Upstream `destroy()` head of the indicator class; stops the blink timer.
const DESTROY_HEAD: &str = r#"    destroy() {
      this._destroyed = true;"#;

/// Upstream `refreshRamValue` options pair; `flashLabel` is added after the value
/// label so only the RAM call site (not swap) arms the flash hook.
const RAM_OPTIONS_ANCHOR: &str = r#"            valueLabel: indicator._ramValue,
            unitLabel: indicator._ramUnit,"#;

/// Upstream `refreshDiskSpaceValue` fulfilled-branch head; the per-filesystem
/// free-space report is appended after it. Present in both the upstream and the
/// per-disk-patched forms of the function.
const DISK_ENTRY_ANCHOR: &str = r#"          hasSuccess = true;
          const entry = result.value;"#;

/// Failures when the upstream anchors are missing or files cannot be read/written.
#[derive(Debug, Error)]
pub enum FlashError {
    /// Neither the upstream snippet nor the patch marker was found.
    #[error("Could not find target code in {0} - unsupported extension version")]
    MissingTarget(String),
    /// File could not be read or written.
    #[error("Could not read or write {0}: {1}")]
    Io(String, std::io::Error),
}

impl From<PatchTargetMissing> for FlashError {
    fn from(err: PatchTargetMissing) -> Self {
        FlashError::MissingTarget(err.0)
    }
}

/// Build the flash-controller method block injected before [`NOTIFY_ANCHOR`].
///
/// Parameters: ram_free_percent - free-RAM percent that arms the RAM flash; disk_free_percent - free-space percent that arms the disk flash; interval_ms - blink half-period in milliseconds.
/// Returns: the marker-headed JavaScript method block ending with [`NOTIFY_ANCHOR`].
fn flash_methods(ram_free_percent: u32, disk_free_percent: u32, interval_ms: u32) -> String {
    format!(
        r#"{SUPPORT_MARKER}
    // Slowly blink a panel indicator while its resource runs low: the RAM
    // label while free RAM stays below {ram_free_percent}%, the disk-space box
    // while any monitored filesystem stays below {disk_free_percent}% free.
    _flashEnsureState() {{
      if (!this._flashActors) this._flashActors = new Map();
      if (!this._flashLowDisks) this._flashLowDisks = new Set();
    }}

    _flashSet(key, active, actor) {{
      this._flashEnsureState();
      if (!actor) {{
        this._flashSyncTimer();
        return;
      }}
      if (active) {{
        this._flashActors.set(key, actor);
      }} else {{
        this._flashActors.delete(key);
        try {{
          actor.opacity = 255;
        }} catch (e) {{}}
      }}
      this._flashSyncTimer();
    }}

    _flashNoteDiskFree(filesystem, availableBytes, totalBytes) {{
      this._flashEnsureState();
      const low =
        Number.isFinite(availableBytes) &&
        totalBytes > 0 &&
        (100 * availableBytes) / totalBytes < {disk_free_percent};
      if (low) {{
        this._flashLowDisks.add(filesystem);
      }} else {{
        this._flashLowDisks.delete(filesystem);
      }}
      this._flashSet("diskSpace", this._flashLowDisks.size > 0, this._diskSpaceBox);
    }}

    _flashSyncTimer() {{
      const shouldRun = this._flashActors && this._flashActors.size > 0;
      if (shouldRun && !this._flashTimeoutId) {{
        this._flashDim = false;
        this._flashTimeoutId = GLib.timeout_add(GLib.PRIORITY_DEFAULT, {interval_ms}, () => {{
          return this._flashTick();
        }});
      }} else if (!shouldRun && this._flashTimeoutId) {{
        GLib.Source.remove(this._flashTimeoutId);
        this._flashTimeoutId = 0;
        this._flashRestoreAll();
      }}
    }}

    _flashTick() {{
      this._flashDim = !this._flashDim;
      const opacity = this._flashDim ? 64 : 255;
      if (this._flashActors) {{
        this._flashActors.forEach((actor) => {{
          try {{
            actor.opacity = opacity;
          }} catch (e) {{}}
        }});
      }}
      return GLib.SOURCE_CONTINUE;
    }}

    _flashRestoreAll() {{
      if (this._flashActors) {{
        this._flashActors.forEach((actor) => {{
          try {{
            actor.opacity = 255;
          }} catch (e) {{}}
        }});
      }}
    }}

    _flashStop() {{
      if (this._flashTimeoutId) {{
        GLib.Source.remove(this._flashTimeoutId);
        this._flashTimeoutId = 0;
      }}
      this._flashRestoreAll();
      this._flashActors = new Map();
      this._flashLowDisks = new Set();
    }}

{NOTIFY_ANCHOR}"#
    )
}

/// Build the patched `_applyMemoryDisplay` tail with the RAM flash hook.
///
/// Parameters: ram_free_percent - free-RAM percent below which the RAM label flashes.
/// Returns: [`MEMORY_DISPLAY_TAIL`] with the flash hook inserted before its closing brace.
fn memory_display_tail(ram_free_percent: u32) -> String {
    format!(
        r#"      }} else {{
        setAlertActive(false);
      }}

      valueLabel.style = this._getUsageColor(display.value, colors);
      valueLabel.text = `${{this._getValueFixed(display.value)}}`;
      unitLabel.text = display.unit;

      // Low-resource flash (patched by rm-monitor patch-flash): blink the RAM
      // label while free RAM stays below the patched threshold.
      if (options.flashLabel) {{
        const freePercent =
          display.total > 0 ? (100 * display.available) / display.total : 100;
        this._flashSet("ram", freePercent < {ram_free_percent}, options.flashLabel);
      }}
    }}"#
    )
}

/// Patch `extension.js`: inject the flash controller, hook `_applyMemoryDisplay`,
/// and stop the timer from `destroy()`.
///
/// Parameters: content - current extension.js text; ram_free_percent - RAM free-% threshold; disk_free_percent - disk free-% threshold; interval_ms - blink half-period ms.
/// Returns: `(patched_text, changed)`; `changed` is false when the marker already proves the patch.
fn patch_extension_js(
    content: &str,
    ram_free_percent: u32,
    disk_free_percent: u32,
    interval_ms: u32,
) -> Result<(String, bool), FlashError> {
    if content.contains(SUPPORT_MARKER) {
        logging::info("Low-resource flash already patched — skipping");
        return Ok((content.to_string(), false));
    }

    let (with_methods, _) = replace_known_snippet(
        content,
        &[NOTIFY_ANCHOR],
        &flash_methods(ram_free_percent, disk_free_percent, interval_ms),
        SUPPORT_MARKER,
        "extension.js flash-controller block",
    )?;
    let (with_ram_hook, _) = replace_known_snippet(
        &with_methods,
        &[MEMORY_DISPLAY_TAIL],
        &memory_display_tail(ram_free_percent),
        SUPPORT_MARKER,
        "extension.js _applyMemoryDisplay flash hook",
    )?;
    let (patched, _) = replace_known_snippet(
        &with_ram_hook,
        &[DESTROY_HEAD],
        &format!("{DESTROY_HEAD}\n      this._flashStop();"),
        SUPPORT_MARKER,
        "extension.js destroy() flash cleanup",
    )?;
    Ok((patched, true))
}

/// Patch `services/refreshers.js`: arm the RAM flash label and report per-disk
/// free bytes.
///
/// Parameters: content - current refreshers.js text.
/// Returns: `(patched_text, changed)`; `changed` is false when the extension-side marker proves the patch.
fn patch_refreshers_js(content: &str) -> Result<(String, bool), FlashError> {
    if content.contains("_flashNoteDiskFree(") {
        logging::info("refreshers.js flash hooks already patched — skipping");
        return Ok((content.to_string(), false));
    }

    let ram_replacement = r#"            valueLabel: indicator._ramValue,
            flashLabel: indicator._ramValue,
            unitLabel: indicator._ramUnit,"#;
    let (with_ram, _) = replace_known_snippet(
        content,
        &[RAM_OPTIONS_ANCHOR],
        ram_replacement,
        "flashLabel: indicator._ramValue",
        "refreshers.js refreshRamValue flashLabel",
    )?;
    let disk_replacement = r#"          hasSuccess = true;
          const entry = result.value;
          indicator._flashNoteDiskFree(
            entry.filesystem,
            entry.availableBytes,
            entry.availableBytes + entry.usedBytes
          );"#;
    let (patched, _) = replace_known_snippet(
        &with_ram,
        &[DISK_ENTRY_ANCHOR],
        disk_replacement,
        "_flashNoteDiskFree(",
        "refreshers.js refreshDiskSpaceValue free report",
    )?;
    Ok((patched, true))
}

/// Patch the installed extension directory in one atomic batch.
///
/// Parameters: extension_dir - installed Resource Monitor extension directory; ram_free_percent - RAM free-% threshold; disk_free_percent - disk free-% threshold; interval_ms - blink half-period ms.
/// Returns: `Ok(true)` when files were rewritten, `Ok(false)` when already patched, `Err` when anchors are missing or files cannot be read.
pub fn patch_extension(
    extension_dir: &Path,
    ram_free_percent: u32,
    disk_free_percent: u32,
    interval_ms: u32,
) -> Result<bool, FlashError> {
    let extension_js = extension_dir.join("extension.js");
    let refreshers_js = extension_dir.join("services").join("refreshers.js");

    let extension_content = fs::read_to_string(&extension_js)
        .map_err(|err| FlashError::Io(extension_js.display().to_string(), err))?;
    let refreshers_content = fs::read_to_string(&refreshers_js)
        .map_err(|err| FlashError::Io(refreshers_js.display().to_string(), err))?;

    let (patched_extension, ext_changed) = patch_extension_js(
        &extension_content,
        ram_free_percent,
        disk_free_percent,
        interval_ms,
    )?;
    let (patched_refreshers, ref_changed) = patch_refreshers_js(&refreshers_content)?;

    if !ext_changed && !ref_changed {
        return Ok(false);
    }

    write_atomic_batch(&[
        (extension_js.clone(), patched_extension),
        (refreshers_js.clone(), patched_refreshers),
    ])
    .map_err(|err| FlashError::Io(extension_dir.display().to_string(), err))?;
    Ok(true)
}

/// CLI entry point for the low-resource flash patcher.
///
/// Parameters: extension_dir - installed Resource Monitor extension directory; ram_free_percent - RAM free-% threshold; disk_free_percent - disk free-% threshold; interval_ms - blink half-period ms.
/// Returns: exit code 0 on success (including already-patched), 1 on failure.
pub fn run(
    extension_dir: &Path,
    ram_free_percent: u32,
    disk_free_percent: u32,
    interval_ms: u32,
) -> i32 {
    logging::info(format!(
        "patch-flash dir={} ram<{}% disk<{}% interval={}ms",
        extension_dir.display(),
        ram_free_percent,
        disk_free_percent,
        interval_ms
    ));
    match patch_extension(
        extension_dir,
        ram_free_percent,
        disk_free_percent,
        interval_ms,
    ) {
        Ok(true) => {
            println!(
                "Patched Resource Monitor to flash RAM/disk indicators when resources run low"
            );
            0
        }
        Ok(false) => {
            println!("Resource Monitor low-resource flashing already patched — skipping");
            0
        }
        Err(err) => {
            logging::error(format!("Failed to patch low-resource flashing: {err}"));
            eprintln!("Failed to patch low-resource flashing: {err}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Minimal upstream-shaped fixtures: only the anchored regions, with the
    // exact indentation the patcher matches on.
    const UPSTREAM_EXTENSION_JS: &str = r#"    destroy() {
      this._destroyed = true;

      if (this._mainTimer) {
        GLib.Source.remove(this._mainTimer);
        this._mainTimer = null;
      }
      super.destroy();
    }

    _applyMemoryDisplay(display, options) {
      if (alertEnabled) {
      } else {
        setAlertActive(false);
      }

      valueLabel.style = this._getUsageColor(display.value, colors);
      valueLabel.text = `${this._getValueFixed(display.value)}`;
      unitLabel.text = display.unit;
    }

    _notifyMemoryAlert(title, message) {
      Main.notify(title, message);
    }
"#;

    const UPSTREAM_REFRESHERS_JS: &str = r#"export function refreshRamValue(indicator) {
          {
            valueLabel: indicator._ramValue,
            unitLabel: indicator._ramUnit,
            colors: indicator._ramColors,
          }
"#;

    const UPSTREAM_DISK_LOOP: &str = r#"        results.forEach((result) => {
          if (result.status !== "fulfilled") {
            return;
          }

          hasSuccess = true;
          const entry = result.value;
"#;

    fn upstream_dir() -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("temp dir");
        fs::create_dir_all(dir.path().join("services")).expect("services dir");
        fs::write(dir.path().join("extension.js"), UPSTREAM_EXTENSION_JS).expect("extension.js");
        fs::write(
            dir.path().join("services").join("refreshers.js"),
            format!("{UPSTREAM_REFRESHERS_JS}\n{UPSTREAM_DISK_LOOP}"),
        )
        .expect("refreshers.js");
        dir
    }

    #[test]
    fn flash_methods_bake_the_thresholds_and_marker() {
        let block = flash_methods(15, 5, 1000);
        assert!(block.starts_with(SUPPORT_MARKER));
        assert!(block.contains("free RAM stays below 15%"));
        assert!(block.contains("below 5% free"));
        assert!(block.contains("GLib.timeout_add(GLib.PRIORITY_DEFAULT, 1000,"));
        assert!(block.ends_with(NOTIFY_ANCHOR));
    }

    #[test]
    fn extension_js_gets_controller_ram_hook_and_destroy_cleanup() {
        let (patched, changed) =
            patch_extension_js(UPSTREAM_EXTENSION_JS, 15, 5, 1000).expect("patch upstream fixture");
        assert!(changed);
        assert!(patched.contains(SUPPORT_MARKER));
        assert!(patched.contains("_flashNoteDiskFree(filesystem, availableBytes, totalBytes)"));
        assert!(patched.contains("this._flashSet(\"ram\", freePercent < 15, options.flashLabel);"));
        assert!(patched.contains("this._flashStop();"));
        // The upstream method bodies survive around the injected block.
        assert!(patched.contains("_notifyMemoryAlert(title, message) {"));
        assert!(patched.contains("valueLabel.style = this._getUsageColor(display.value, colors);"));
    }

    #[test]
    fn refreshers_js_gets_ram_label_and_disk_report_hooks() {
        let content = format!("{UPSTREAM_REFRESHERS_JS}\n{UPSTREAM_DISK_LOOP}");
        let (patched, changed) = patch_refreshers_js(&content).expect("patch upstream fixture");
        assert!(changed);
        assert!(patched.contains("flashLabel: indicator._ramValue,"));
        assert!(patched.contains("indicator._flashNoteDiskFree("));
        assert!(patched.contains("entry.availableBytes + entry.usedBytes"));
    }

    #[test]
    fn re_running_the_patch_is_idempotent() {
        let dir = upstream_dir();
        assert!(patch_extension(dir.path(), 15, 5, 1000).expect("first run"));
        let once = fs::read_to_string(dir.path().join("extension.js")).expect("read");
        let refreshers_once =
            fs::read_to_string(dir.path().join("services").join("refreshers.js")).expect("read");
        assert!(!patch_extension(dir.path(), 15, 5, 1000).expect("second run"));
        assert_eq!(
            once,
            fs::read_to_string(dir.path().join("extension.js")).expect("read")
        );
        assert_eq!(
            refreshers_once,
            fs::read_to_string(dir.path().join("services").join("refreshers.js")).expect("read")
        );
    }

    #[test]
    fn run_writes_the_patched_files() {
        let dir = upstream_dir();
        assert_eq!(run(dir.path(), 15, 5, 1000), 0);
        let extension = fs::read_to_string(dir.path().join("extension.js")).expect("read");
        assert!(extension.contains(SUPPORT_MARKER));
        assert_eq!(run(dir.path(), 15, 5, 1000), 0);
    }

    #[test]
    fn run_exits_one_for_unsupported_content() {
        let dir = tempfile::tempdir().expect("temp dir");
        fs::create_dir_all(dir.path().join("services")).expect("services dir");
        fs::write(dir.path().join("extension.js"), "// nothing to patch\n").expect("write");
        fs::write(
            dir.path().join("services").join("refreshers.js"),
            "// nothing to patch\n",
        )
        .expect("write");
        assert_eq!(run(dir.path(), 15, 5, 1000), 1);
    }

    #[test]
    fn run_exits_one_for_a_missing_directory() {
        let dir = tempfile::tempdir().expect("temp dir");
        assert_eq!(run(&dir.path().join("missing"), 15, 5, 1000), 1);
    }

    #[test]
    fn missing_anchor_leaves_both_files_untouched() {
        let dir = tempfile::tempdir().expect("temp dir");
        fs::create_dir_all(dir.path().join("services")).expect("services dir");
        // extension.js has the controller anchors but refreshers.js does not:
        // the batch must fail before renaming either file.
        fs::write(dir.path().join("extension.js"), UPSTREAM_EXTENSION_JS).expect("write");
        fs::write(
            dir.path().join("services").join("refreshers.js"),
            "// nothing to patch\n",
        )
        .expect("write");
        assert!(patch_extension(dir.path(), 15, 5, 1000).is_err());
        assert_eq!(
            UPSTREAM_EXTENSION_JS,
            fs::read_to_string(dir.path().join("extension.js")).expect("read")
        );
        assert!(!dir.path().join("extension.js.tmp").exists());
    }
}
