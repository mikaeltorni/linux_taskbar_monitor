//! File-level patching entry points for containers.js / refreshers.js / extension.js.

use std::path::{Path, PathBuf};

use regex::Regex;

use super::migrate::*;
use super::snippets::*;
use super::text::normalize_disk_container_styles;
use crate::patch_text::{
    replace_known_snippet, replace_known_snippet_optional, replace_known_snippet_or_patterns,
    replace_known_snippet_with_migration, Migration, PatchTargetMissing,
};

// ── File-level patching ──────────────────────────────────────────────────────

/// Apply the `DiskContainerSpace` rewrite to `containers.js` content.
///
/// # Parameters
/// - `content`: Current `containers.js` content.
pub fn patch_containers(content: &str) -> Result<String, PatchTargetMissing> {
    // The KB variant is the same upstream class with a different default unit
    // label, so derive it instead of duplicating the whole snippet.
    let original_kb = ORIGINAL_DISK_CONTAINER.replacen(
        r#"_createUnitLabel("GB")"#,
        r#"_createUnitLabel("KB")"#,
        1,
    );
    let snippets: Vec<&str> = vec![
        ORIGINAL_DISK_CONTAINER,
        original_kb.as_str(),
        BROKEN_PATCHED_DISK_CONTAINER,
    ];
    let migrations = [
        Migration {
            from: STYLE_DISK_UNIT_FROM,
            to: STYLE_DISK_UNIT_TO,
            all: true,
            required_marker: Some(SECONDARY_INIT_MARKER),
        },
        Migration {
            from: STYLE_DISK_SECONDARY_FROM,
            to: STYLE_DISK_SECONDARY_TO,
            all: false,
            required_marker: Some(SECONDARY_INIT_MARKER),
        },
    ];

    let (patched, _status) = replace_known_snippet_with_migration(
        content,
        &snippets,
        FIXED_DISK_CONTAINER,
        DISK_CONTAINER_MARKER,
        &migrations,
        "DiskContainerSpace",
    )?;
    Ok(normalize_disk_container_styles(&patched))
}

/// Apply every disk-space edit to `refreshers.js` content.
///
/// # Parameters
/// - `content`: Current `refreshers.js` content.
pub fn patch_refreshers(content: &str) -> Result<String, PatchTargetMissing> {
    // Both upstream forms are literal text; escaping them keeps the JavaScript
    // patcher's "patterns before snippets" precedence without hand-writing
    // regex syntax.
    let patterns = [
        Regex::new(&regex::escape(&format!(
            "{UPSTREAM_DISPLAY_BLOCK}{CURRENT_UPSTREAM_UPDATE}"
        )))
        .expect("escaped literal is a valid pattern"),
        Regex::new(&regex::escape(&format!(
            "{UPSTREAM_DISPLAY_BLOCK}{ORIGINAL_REFRESH_UPDATE}"
        )))
        .expect("escaped literal is a valid pattern"),
    ];

    let (patched, _status) = replace_known_snippet_or_patterns(
        content,
        &[
            ORIGINAL_REFRESH_UPDATE,
            BROKEN_PATCHED_REFRESH_UPDATE,
            SPACE_USED_PATCHED_REFRESH_UPDATE,
            ACTIVITY_PERCENT_FREE_GB_REFRESH_UPDATE,
            FREE_GB_PRIMARY_ACTIVITY_REFRESH_UPDATE,
            USED_GB_ACTIVITY_REFRESH_UPDATE,
        ],
        &patterns,
        FIXED_REFRESH_UPDATE,
        REFRESH_UPDATE_MARKER,
        "refreshers.js disk space update",
    )?;

    let patched = migrate_disk_usage_style(&patched);
    let patched = migrate_disk_usage_style_gradient(&patched);
    let patched = remove_stale_disk_space_display_block(&patched);
    let patched = migrate_disk_space_primary_to_free_gb(&patched);
    let patched = migrate_disk_activity_style(&patched);
    let patched = replace_known_snippet_optional(
        &patched,
        &[ORIGINAL_DISK_REFRESH_RESULT],
        FIXED_DISK_REFRESH_RESULT,
        DISK_ROW_KEY_MARKER,
        "refreshers.js disk space row key",
    );
    // The current refresh body reads entry.devicePath; optional skip must not
    // leave that field missing after a successful refresh-body rewrite.
    if !patched.contains(DISK_ROW_KEY_MARKER) {
        return Err(PatchTargetMissing(
            "refreshers.js disk space row key (devicePath)".to_string(),
        ));
    }
    ensure_disk_activity_helper(&patched)
}

/// Key the extension's disk-space rows by mount point.
///
/// # Parameters
/// - `content`: Current `extension.js` content.
pub fn patch_extension(content: &str) -> Result<String, PatchTargetMissing> {
    let (patched, _status) = replace_known_snippet(
        content,
        &[ORIGINAL_EXTENSION_DISK_LIST],
        FIXED_EXTENSION_DISK_LIST,
        EXTENSION_DISK_KEY_MARKER,
        "extension.js disk space row key",
    )?;
    Ok(patched)
}

pub(crate) fn sibling(containers_path: &Path, relative: &[&str]) -> PathBuf {
    let mut path = containers_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("..");
    for part in relative {
        path = path.join(part);
    }
    path
}
