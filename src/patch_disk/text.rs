//! Pure text transforms over `containers.js`: unit-label style normalization.

use super::snippets::{UNIT_STYLE_LINE, UNIT_TEXT_LINE};

// ── Pure text transforms ─────────────────────────────────────────────────────

/// Ensure each disk unit label gets its style applied exactly once.
///
/// Inserts a missing `.style = style;` assignment after the unit-text line and
/// collapses duplicate assignments produced by re-running the patch.
///
/// # Parameters
/// - `content`: `containers.js` content after the main patch.
pub fn normalize_disk_container_styles(content: &str) -> String {
    let mut inserted = String::with_capacity(content.len());
    let mut rest = content;
    while let Some(index) = rest.find(UNIT_TEXT_LINE) {
        let end = index + UNIT_TEXT_LINE.len();
        inserted.push_str(&rest[..end]);
        if !rest[end..].starts_with(UNIT_STYLE_LINE) {
            inserted.push_str(UNIT_STYLE_LINE);
        }
        rest = &rest[end..];
    }
    inserted.push_str(rest);

    let mut collapsed = String::with_capacity(inserted.len());
    let mut rest = inserted.as_str();
    while let Some(index) = rest.find(UNIT_STYLE_LINE) {
        collapsed.push_str(&rest[..index]);
        collapsed.push_str(UNIT_STYLE_LINE);
        let mut end = index;
        while rest[end..].starts_with(UNIT_STYLE_LINE) {
            end += UNIT_STYLE_LINE.len();
        }
        rest = &rest[end..];
    }
    collapsed.push_str(rest);
    collapsed
}
