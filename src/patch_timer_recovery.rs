//! Restart Resource Monitor timers that stop while the panel stays loaded.
//!
//! Installs the bundled `timerRecovery.js` module and starts it right after the
//! extension creates its task runner.
use std::path::Path;

use crate::logging;
use crate::patch_file::{patch_or_report, read_target};
use crate::patch_text::{insert_after_line, write_atomic_batch, PatchTargetMissing};

const MODULE: &str = include_str!("patch_timer_recovery/timerRecovery.js");
const ANCHOR: &str = "this._refreshTaskRunner = new RefreshTaskRunner();";
const CALL: &str = "installTimerRecovery(this);";
const IMPORT: &str = "import {installTimerRecovery} from \"./timerRecovery.js\";\n";

/// Import the module and call it after the task runner is created.
/// Parameters: text - contents of `extension.js`.
/// Returns: patched contents, or the missing anchor.
fn patch_extension(text: &str) -> Result<String, PatchTargetMissing> {
    logging::debug(format!("patch_extension bytes={}", text.len()));
    let hooked = insert_after_line(text, ANCHOR, &format!("      {CALL}\n"))?;
    if text.contains(CALL) {
        return Ok(text.to_string());
    }
    Ok(format!("{IMPORT}{hooked}"))
}

/// Patch the extension and install the recovery module.
/// Parameters: extension_dir - extracted or installed extension.
/// Returns: process exit code, 0 when patched and 1 after reporting a failure.
pub fn run(extension_dir: &Path) -> i32 {
    logging::info(format!(
        "patch-timer-recovery dir={}",
        extension_dir.display()
    ));
    let extension = extension_dir.join("extension.js");
    let Some(text) = read_target(&extension) else {
        return 1;
    };
    let Some(patched) = patch_or_report(patch_extension(&text)) else {
        return 1;
    };
    let files = [
        (extension, patched),
        (extension_dir.join("timerRecovery.js"), MODULE.to_string()),
    ];
    if patch_or_report(write_atomic_batch(&files)).is_none() {
        return 1;
    }
    logging::debug("patch-timer-recovery status=0");
    0
}
