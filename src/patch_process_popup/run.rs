//! CLI entry point for the process-popup patcher.

use std::path::Path;

use super::patch::patch_extension_js;
use crate::logging;
use crate::patch_file;

/// CLI entry point for the process-popup patcher.
///
/// # Parameters
/// - `extension_path`: Path to the extension's `extension.js`.
/// - `window_minutes`: Trailing window the popup ranks processes over.
///
/// Returns `0` on success (including the already-applied case) and `1` when an
/// upstream anchor is missing or the file cannot be read/written.
pub fn run(extension_path: &Path, window_minutes: u32) -> i32 {
    logging::info(format!(
        "patch-process-popup path={} window_minutes={window_minutes}",
        extension_path.display()
    ));

    let Some(changed) = patch_file::patch_file(extension_path, |content| {
        patch_extension_js(content, window_minutes)
    }) else {
        return 1;
    };

    if !changed {
        logging::info("Process popup already applied; nothing to do.");
        println!("Process popup already applied; nothing to do.");
        return 0;
    }

    logging::info(format!(
        "Patched {}: left-click now shows top process users over {window_minutes} min.",
        extension_path.display()
    ));
    println!(
        "Patched {}: left-click now shows top process users over {window_minutes} min.",
        extension_path.display()
    );
    0
}
