//! CLI entry point for the process-popup patcher.

use std::fs;
use std::path::Path;

use super::patch::patch_extension_js;
use crate::logging;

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

    let content = match fs::read_to_string(extension_path) {
        Ok(content) => content,
        Err(err) => {
            logging::error(format!(
                "Could not read {}: {err}",
                extension_path.display()
            ));
            eprintln!("Could not read {}: {err}", extension_path.display());
            return 1;
        }
    };

    let (patched, changed) = match patch_extension_js(&content, window_minutes) {
        Ok(result) => result,
        Err(err) => {
            logging::error(err.to_string());
            eprintln!("{err}");
            return 1;
        }
    };

    if !changed {
        logging::info("Process popup already applied; nothing to do.");
        println!("Process popup already applied; nothing to do.");
        return 0;
    }

    if let Err(err) = crate::patch_text::write_atomic(extension_path, &patched) {
        logging::error(format!(
            "Could not write {}: {err}",
            extension_path.display()
        ));
        eprintln!("Could not write {}: {err}", extension_path.display());
        return 1;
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
