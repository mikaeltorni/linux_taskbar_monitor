//! Version-tolerant migrations of older patched refreshers.js forms and the
//! disk-activity/colour helper injector.

use super::js_edit::{extract_js_function, replace_js_function};
use super::snippets::*;
use crate::logging;
use crate::patch_text::PatchTargetMissing;

/// Upgrade a stale helper body in place when the installed function differs from `current_body`.
///
/// # Arguments
/// - `content`: current `refreshers.js` content.
/// - `marker`: function header marker used to locate the installed body.
/// - `current_body`: the expected full function text (header through closing brace).
/// - `what`: human-readable helper name used in log/error messages.
///
/// # Returns
/// `Ok(Some(upgraded))` when the body was replaced, `Ok(None)` when already
/// current or the marker is absent, `Err` when the marker is present but the
/// body can neither be extracted nor replaced.
fn upgrade_stale_helper(
    content: &str,
    marker: &str,
    current_body: &str,
    what: &str,
) -> Result<Option<String>, PatchTargetMissing> {
    if !content.contains(marker) {
        return Ok(None);
    }
    // Compare the installed function body against the current body rather
    // than checking for one known-stale marker, so any drift (not just the
    // LVM/mapper fix) gets upgraded. `unwrap_or(true)` treats "marker text
    // present but bounds cannot be extracted" as needing replacement too;
    // `replace_js_function` below fails hard in that same case.
    let needs_replace = extract_js_function(content, marker)
        .map(|body| body != current_body)
        .unwrap_or(true);
    if !needs_replace {
        return Ok(None);
    }
    match replace_js_function(content, marker, current_body) {
        Some(upgraded) => {
            logging::info(format!("Upgraded refreshers.js {what} body"));
            println!("Upgraded refreshers.js {what} body");
            Ok(Some(upgraded))
        }
        None => Err(PatchTargetMissing(format!(
            "refreshers.js {what} (stale body, cannot upgrade)"
        ))),
    }
}

/// Inject the missing colour/activity helpers at the appropriate anchor.
///
/// # Arguments
/// - `content`: current `refreshers.js` content after stale-helper upgrades.
/// - `missing_helpers`: the joined helper texts to inject.
///
/// # Returns
/// the patched content with the helpers inserted before the activity helper,
/// the refresh function, or at the top of the file.
fn inject_missing_helpers(content: &str, missing_helpers: &str) -> String {
    if content.contains(ACTIVITY_HELPER_MARKER) {
        logging::info("Patched refreshers.js disk color helpers");
        println!("Patched refreshers.js disk color helpers");
        return content.replacen(
            ACTIVITY_HELPER_MARKER,
            &format!("{missing_helpers}\n\n{ACTIVITY_HELPER_MARKER}"),
            1,
        );
    }

    let helper = format!("{missing_helpers}\n\n{DISK_ACTIVITY_HELPER_BODY}");
    if content.contains(REFRESH_FUNCTION_MARKER) {
        logging::info("Patched refreshers.js disk activity helper");
        println!("Patched refreshers.js disk activity helper");
        return content.replacen(
            REFRESH_FUNCTION_MARKER,
            &format!("{helper}\n\n{REFRESH_FUNCTION_MARKER}"),
            1,
        );
    }

    logging::info("Prepended refreshers.js disk activity helper");
    println!("Prepended refreshers.js disk activity helper");
    format!("{helper}\n\n{content}")
}

/// Ensure refreshers.js defines the disk-activity, usage-colour, and
/// capacity-scaled free-space-colour helpers, injecting whichever is missing
/// at the appropriate anchor and upgrading stale helper bodies.
///
/// # Parameters
/// - `content`: `refreshers.js` content.
pub fn ensure_disk_activity_helper(content: &str) -> Result<String, PatchTargetMissing> {
    let mut content = content.to_string();

    if let Some(upgraded) = upgrade_stale_helper(
        &content,
        ACTIVITY_HELPER_MARKER,
        DISK_ACTIVITY_HELPER_BODY,
        "disk activity helper",
    )? {
        content = upgraded;
    }
    if let Some(upgraded) = upgrade_stale_helper(
        &content,
        FREE_SPACE_COLOR_HELPER_MARKER,
        DISK_FREE_SPACE_STYLE_HELPER,
        "disk free-space color helper",
    )? {
        content = upgraded;
    }

    let has_activity = content.contains(ACTIVITY_HELPER_MARKER);
    let has_color = content.contains(COLOR_HELPER_MARKER);
    let has_free_space_color = content.contains(FREE_SPACE_COLOR_HELPER_MARKER);
    if has_activity && has_color && has_free_space_color {
        return Ok(content);
    }

    let mut missing_helpers = Vec::new();
    if !has_color {
        missing_helpers.push(DISK_USAGE_STYLE_HELPER);
    }
    if !has_free_space_color {
        missing_helpers.push(DISK_FREE_SPACE_STYLE_HELPER);
    }
    let missing_helpers = missing_helpers.join("\n\n");

    Ok(inject_missing_helpers(&content, &missing_helpers))
}

/// Switch the primary disk style from the generic gradient helper to the
/// dedicated `getDiskUsagePercentStyle` helper.
///
/// # Parameters
/// - `content`: `refreshers.js` content.
pub fn migrate_disk_usage_style(content: &str) -> String {
    const GENERIC: &str = "          const primaryStyle = indicator._getUsageColor(diskSpaceUsageDisplay.value, indicator._diskSpaceColors);";
    const DIRECT: &str =
        "          const primaryStyle = getDiskUsagePercentStyle(diskSpaceUsageDisplay.value);";

    if !content.contains(GENERIC) {
        return content.to_string();
    }

    logging::info("Migrated refreshers.js disk usage color style");
    println!("Migrated refreshers.js disk usage color style");
    content.replacen(GENERIC, DIRECT, 1)
}

/// Upgrade an older "muddy" disk usage gradient to the brighter
/// green -> yellow -> red gradient.
///
/// # Parameters
/// - `content`: `refreshers.js` content.
pub fn migrate_disk_usage_style_gradient(content: &str) -> String {
    const MUDDY: &str = "  const ratio = Math.max(0, Math.min(1, value / 100));\n  const red = Math.round(255 * ratio);\n  const green = Math.round(255 * (1 - ratio));";
    const BRIGHT: &str = "  const ratio = Math.max(0, Math.min(1, value / 100));\n  const red = ratio <= 0.5 ? Math.round(510 * ratio) : 255;\n  const green = ratio <= 0.5 ? 255 : Math.round(510 * (1 - ratio));";

    if !content.contains(MUDDY) {
        return content.to_string();
    }

    logging::info("Migrated refreshers.js disk usage color gradient");
    println!("Migrated refreshers.js disk usage color gradient");
    content.replacen(MUDDY, BRIGHT, 1)
}

/// Migrate the primary disk display from "used percent" to "free GB".
///
/// Switches the monitor/unit-type/unit-measure settings and scales the colour
/// from zero through the filesystem's total capacity. Each substitution is
/// applied only when its source is present.
///
/// # Parameters
/// - `content`: `refreshers.js` content.
pub fn migrate_disk_space_primary_to_free_gb(content: &str) -> String {
    const FREE_SPACE_STYLE: &str = r#"          const primaryStyle = getDiskFreeSpaceStyle(
            entry.availableBytes,
            entry.availableBytes + entry.usedBytes
          );"#;
    const SUBSTITUTIONS: [(&str, &str); 5] = [
        (
            "            monitor: \"used\",",
            "            monitor: \"free\",",
        ),
        (
            "            unitType: \"perc\",",
            "            unitType: \"numeric\",",
        ),
        (
            "            unitMeasure: indicator._diskSpaceUnitMeasure,",
            "            unitMeasure: \"g\",",
        ),
        (
            "          const primaryStyle = getDiskUsagePercentStyle(diskSpaceUsageDisplay.value);",
            FREE_SPACE_STYLE,
        ),
        (
            "          const primaryStyle = getDiskUsagePercentStyle(entry.usedPercent);",
            FREE_SPACE_STYLE,
        ),
    ];

    let mut migrated = content.to_string();
    for (from, to) in SUBSTITUTIONS {
        if migrated.contains(from) {
            migrated = migrated.replacen(from, to, 1);
        }
    }

    if migrated != content {
        logging::info("Migrated refreshers.js disk primary display to free GB");
        println!("Migrated refreshers.js disk primary display to free GB");
    }

    migrated
}

/// Add a colour style to the secondary disk-activity (live IO %) label.
///
/// # Parameters
/// - `content`: `refreshers.js` content.
pub fn migrate_disk_activity_style(content: &str) -> String {
    const MARKER: &str = "const activityStyle = getDiskUsagePercentStyle(activityPercent);";
    const ACTIVITY_LINE: &str =
        "          const activityPercent = getDiskSpaceActivityPercent(indicator, entry.devicePath);";
    const SECONDARY_CALL: &str = r#"          indicator._diskSpaceBox.update_element_secondary_value(
            entry.filesystem,
            `${indicator._getValueFixed(activityPercent, "diskSpace")}`,
            "%"
          );"#;
    const STYLED_SECONDARY_CALL: &str = r#"          indicator._diskSpaceBox.update_element_secondary_value(
            entry.filesystem,
            `${indicator._getValueFixed(activityPercent, "diskSpace")}`,
            "%",
            activityStyle
          );"#;

    if content.contains(MARKER) {
        return content.to_string();
    }

    if !content.contains(ACTIVITY_LINE) || !content.contains(SECONDARY_CALL) {
        return content.to_string();
    }

    logging::info("Migrated refreshers.js disk activity color style");
    println!("Migrated refreshers.js disk activity color style");
    content
        .replacen(
            ACTIVITY_LINE,
            &format!("{ACTIVITY_LINE}\n          {MARKER}"),
            1,
        )
        .replacen(SECONDARY_CALL, STYLED_SECONDARY_CALL, 1)
}

/// Remove a stale disk-space display block left by earlier patch revisions that
/// would otherwise sit before the current usage patch.
///
/// # Parameters
/// - `content`: `refreshers.js` content.
pub fn remove_stale_disk_space_display_block(content: &str) -> String {
    let mut search_from = 0;
    while let Some(relative) = content[search_from..].find(UPSTREAM_DISPLAY_BLOCK) {
        let start = search_from + relative;
        let end = start + UPSTREAM_DISPLAY_BLOCK.len();
        if content[end..].starts_with(REFRESH_UPDATE_MARKER) {
            logging::info("Removed stale refreshers.js disk space display block");
            println!("Removed stale refreshers.js disk space display block");
            let mut out = String::with_capacity(content.len());
            out.push_str(&content[..start]);
            out.push_str(&content[end..]);
            return out;
        }
        search_from = start + 1;
    }
    content.to_string()
}
