//! Read, transform and atomically write one patched extension file.
//!
//! Owns the failure reporting shared by every `rm-monitor patch-*` entry point
//! so each patcher only supplies its transform and its success messages.
use std::fmt::Display;
use std::fs;
use std::path::Path;

use crate::logging;
use crate::patch_text;

/// Read a patch target, reporting a failure to the log and stderr.
/// Parameters: path - file to read.
/// Returns: the file contents, or none after reporting the read error.
pub fn read_target(path: &Path) -> Option<String> {
    logging::debug(format!("read_target path={}", path.display()));
    match fs::read_to_string(path) {
        Ok(content) => Some(content),
        Err(err) => {
            logging::error(format!("Could not read {}: {err}", path.display()));
            eprintln!("Could not read {}: {err}", path.display());
            None
        }
    }
}

/// Unwrap a transform result, reporting a failure to the log and stderr.
/// Parameters: result - outcome of one patch transform.
/// Returns: the transform's value, or none after reporting its error.
pub fn patch_or_report<T, E: Display>(result: Result<T, E>) -> Option<T> {
    logging::debug(format!("patch_or_report ok={}", result.is_ok()));
    match result {
        Ok(value) => Some(value),
        Err(err) => {
            logging::error(err.to_string());
            eprintln!("{err}");
            None
        }
    }
}

/// Patch one file in place, writing only when the transform changed it.
/// Parameters: path - file to patch; transform - returns new content and whether it changed.
/// Returns: whether the file changed, or none after reporting a failure.
pub fn patch_file<E: Display>(
    path: &Path,
    transform: impl FnOnce(&str) -> Result<(String, bool), E>,
) -> Option<bool> {
    logging::debug(format!("patch_file path={}", path.display()));
    let content = read_target(path)?;
    let (patched, changed) = patch_or_report(transform(&content))?;
    if changed {
        if let Err(err) = patch_text::write_atomic(path, &patched) {
            logging::error(format!("Could not write {}: {err}", path.display()));
            eprintln!("Could not write {}: {err}", path.display());
            return None;
        }
    }
    logging::debug(format!("patch_file changed={changed}"));
    Some(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cover changed, unchanged, rejected, unreadable and unwritable targets.
    /// Parameters: none.
    /// Returns: none after assertions pass.
    #[test]
    fn patch_file_writes_only_successful_changes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("target.js");
        fs::write(&path, "old").unwrap();
        let patch = |text: &str, changed| Ok::<_, String>((text.to_string(), changed));

        assert_eq!(patch_file(&path, |_| patch("ignored", false)), Some(false));
        assert_eq!(patch_file(&path, |_| Err("rejected")), None);
        assert_eq!(fs::read_to_string(&path).unwrap(), "old");
        assert_eq!(patch_file(&path, |_| patch("new", true)), Some(true));
        assert_eq!(fs::read_to_string(&path).unwrap(), "new");
        assert_eq!(
            patch_file(&dir.path().join("missing"), |_| patch("new", true)),
            None
        );
        // A directory at the sibling temp path makes the atomic write fail.
        fs::create_dir(dir.path().join("target.js.tmp")).unwrap();
        assert_eq!(patch_file(&path, |_| patch("newer", true)), None);
        assert_eq!(fs::read_to_string(&path).unwrap(), "new");
    }
}
