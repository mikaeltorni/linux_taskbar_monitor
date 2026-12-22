//! CLI entry point for the disk-space patcher: validate, patch, and atomically
//! write containers.js, services/refreshers.js, and extension.js.

use std::path::{Path, PathBuf};

use super::patch_ops::{patch_containers, patch_extension, patch_refreshers, sibling};
use crate::logging;
use crate::patch_file::{patch_or_report, read_target};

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
