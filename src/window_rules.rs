//! Write the bundled window-rules extension.
//!
//! The rule list ships empty; users add their own rules to the installed file.

use std::path::Path;

use crate::logging;
use crate::patch_text::write_atomic_batch;

const METADATA: &str = include_str!("window_rules/metadata.json");
const EXTENSION: &str = include_str!("window_rules/extension.js");

/// Write both extension files together.
///
/// Parameters: extension_dir - directory to create or refresh.
/// Returns: process exit code, 0 when written and 1 after reporting a failure.
pub fn run(extension_dir: &Path) -> i32 {
    logging::info(format!(
        "install-window-rules dir={}",
        extension_dir.display()
    ));
    let files = [
        (extension_dir.join("metadata.json"), METADATA.to_string()),
        (extension_dir.join("extension.js"), EXTENSION.to_string()),
    ];
    let written = std::fs::create_dir_all(extension_dir).and_then(|()| write_atomic_batch(&files));
    if let Err(err) = written {
        let message = format!("Could not write {}: {err}", extension_dir.display());
        logging::error(&message);
        eprintln!("ERROR: {message}");
        return 1;
    }
    logging::debug("install-window-rules status=0");
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Create the extension, and report a path that cannot be a directory.
    ///
    /// Parameters: none.
    /// Returns: none after assertions pass.
    #[test]
    fn writes_the_extension_or_fails() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("extensions/app-rules@local");
        assert_eq!(run(&target), 0);
        assert_eq!(
            std::fs::read_to_string(target.join("extension.js")).unwrap(),
            EXTENSION
        );
        assert!(METADATA.contains("\"app-rules@local\""));
        assert!(EXTENSION.contains("const RULES = ["));

        let file = dir.path().join("file");
        std::fs::write(&file, "").unwrap();
        assert_eq!(run(&file), 1);
    }
}
