//! CLI entry point for the disk-space patcher: validate, patch, and atomically
//! write containers.js, services/refreshers.js, and extension.js.

use std::fs;
use std::path::{Path, PathBuf};

use super::patch_ops::{patch_containers, patch_extension, patch_refreshers, sibling};
use crate::logging;
use crate::patch_text::PatchTargetMissing;

/// Fail with a logged error when a required target file is missing.
///
/// # Arguments
/// - `path`: the expected file path.
/// - `label`: human-readable file label used in the error message.
///
/// # Returns
/// `true` when the file exists; `false` after logging the error.
fn ensure_target_exists(path: &Path, label: &str) -> bool {
    if path.exists() {
        return true;
    }
    logging::error(format!("Could not find {label} at: {}", path.display()));
    eprintln!("Could not find {label} at: {}", path.display());
    false
}

/// Read a required target file into memory.
///
/// # Arguments
/// - `path`: the file to read.
///
/// # Returns
/// `Some(content)` on success; `None` after logging the read error.
fn read_target(path: &Path) -> Option<String> {
    match fs::read_to_string(path) {
        Ok(content) => Some(content),
        Err(err) => {
            logging::error(format!("Could not read {}: {err}", path.display()));
            eprintln!("Could not read {}: {err}", path.display());
            None
        }
    }
}

/// Convert one file's patch result into patched content.
///
/// # Arguments
/// - `result`: the patch outcome for one target file.
///
/// # Returns
/// `Some(patched)` on success; `None` after logging the patch error.
fn patch_or_report(result: Result<String, PatchTargetMissing>) -> Option<String> {
    match result {
        Ok(content) => Some(content),
        Err(err) => {
            logging::error(err.to_string());
            eprintln!("{err}");
            None
        }
    }
}

pub fn run(containers_path: &Path) -> i32 {
    logging::info(format!("patch-disk path={}", containers_path.display()));

    let refreshers_path = sibling(containers_path, &["services", "refreshers.js"]);
    let extension_path = sibling(containers_path, &["extension.js"]);

    // Validate and transform every required target before writing anything so a
    // mid-run failure cannot leave a half-patched extension tree.
    if !ensure_target_exists(&refreshers_path, "refreshers.js") {
        return 1;
    }
    if !ensure_target_exists(&extension_path, "extension.js") {
        return 1;
    }

    let containers_content = match read_target(containers_path) {
        Some(content) => content,
        None => return 1,
    };
    let refreshers_content = match read_target(&refreshers_path) {
        Some(content) => content,
        None => return 1,
    };
    let extension_content = match read_target(&extension_path) {
        Some(content) => content,
        None => return 1,
    };

    let patched_containers = match patch_or_report(patch_containers(&containers_content)) {
        Some(content) => content,
        None => return 1,
    };
    let patched_refreshers = match patch_or_report(patch_refreshers(&refreshers_content)) {
        Some(content) => content,
        None => return 1,
    };
    let patched_extension = match patch_or_report(patch_extension(&extension_content)) {
        Some(content) => content,
        None => return 1,
    };

    let mut pending: Vec<(PathBuf, String)> = Vec::new();
    if patched_containers != containers_content {
        pending.push((containers_path.to_path_buf(), patched_containers));
    }
    if patched_refreshers != refreshers_content {
        pending.push((refreshers_path.clone(), patched_refreshers));
    }
    if patched_extension != extension_content {
        pending.push((extension_path.clone(), patched_extension));
    }

    let any_changed = !pending.is_empty();
    if any_changed {
        if let Err(err) = crate::patch_text::write_atomic_batch(&pending) {
            logging::error(format!("Could not write patched disk files: {err}"));
            eprintln!("Could not write patched disk files: {err}");
            return 1;
        }
    }

    if any_changed {
        logging::info("Patched Resource Monitor disk free-space and live IO activity display");
        println!("Patched Resource Monitor disk free-space and live IO activity display");
    } else {
        logging::info("Disk free-space and live IO activity display already patched — skipping");
        println!("Disk free-space and live IO activity display already patched — skipping");
    }
    0
}
