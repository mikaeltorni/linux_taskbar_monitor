use super::migrate::*;
use super::patch_ops::*;
use super::run::run;
use super::snippets::*;
use super::text::*;
use std::fs;
use std::path::Path;

/// Current-body marker: LVM/mapper paths need `file_read_link` to match
/// dm-N names in `/proc/diskstats`. Older patched helpers omit this. Only
/// used by tests now; `ensure_disk_activity_helper` upgrades based on a
/// full-body comparison instead of this one marker.
const ACTIVITY_HELPER_CURRENT_MARKER: &str = "GLib.file_read_link(filesystem)";

// ── containers.js ────────────────────────────────────────────────────

#[test]
fn containers_upstream_gb_variant_is_rewritten() {
    let patched = patch_containers(ORIGINAL_DISK_CONTAINER).expect("patch");
    assert!(
        patched.contains("update_element_secondary_value(filesystem, value, unit, style = \"\")")
    );
    assert!(patched.contains("cleanup_elements()"));
    assert!(patched.contains(DISK_CONTAINER_MARKER));
}

#[test]
fn containers_upstream_kb_variant_is_rewritten() {
    let kb = ORIGINAL_DISK_CONTAINER.replacen(
        r#"_createUnitLabel("GB")"#,
        r#"_createUnitLabel("KB")"#,
        1,
    );
    let patched = patch_containers(&kb).expect("patch");
    assert!(patched.contains(DISK_CONTAINER_MARKER));
}

#[test]
fn containers_patch_is_idempotent() {
    let once = patch_containers(ORIGINAL_DISK_CONTAINER).expect("first");
    let twice = patch_containers(&once).expect("second");
    assert_eq!(once, twice);
}

#[test]
fn containers_missing_target_fails_fast() {
    assert!(patch_containers("// unrelated").is_err());
}

#[test]
fn broken_patched_container_migrates_to_fixed_form() {
    // Older broken form already had secondary units but lacked _init /
    // cleanup and used "GB" for the secondary unit. The marker must not
    // short-circuit that migration.
    let patched = patch_containers(BROKEN_PATCHED_DISK_CONTAINER).expect("patch");
    assert!(patched.contains(DISK_CONTAINER_MARKER));
    assert!(patched.contains("cleanup_elements()"));
    assert!(patched.contains(r#"_createUnitLabel("%""#));
    assert!(!patched.contains("this._elementsSecondaryUnit[filesystem] = _createUnitLabel(\"GB\""));
}

#[test]
fn unit_styles_are_inserted_once_and_deduplicated() {
    let missing = format!("x\n{UNIT_TEXT_LINE}y\n");
    let normalized = normalize_disk_container_styles(&missing);
    assert_eq!(
        normalized,
        format!("x\n{UNIT_TEXT_LINE}{UNIT_STYLE_LINE}y\n")
    );

    let duplicated = format!("x\n{UNIT_TEXT_LINE}{UNIT_STYLE_LINE}{UNIT_STYLE_LINE}y\n");
    assert_eq!(
        normalize_disk_container_styles(&duplicated),
        format!("x\n{UNIT_TEXT_LINE}{UNIT_STYLE_LINE}y\n")
    );
}

// ── refreshers.js ────────────────────────────────────────────────────

fn upstream_refreshers() -> String {
    format!(
        "{REFRESH_FUNCTION_MARKER}\n{UPSTREAM_DISPLAY_BLOCK}{CURRENT_UPSTREAM_UPDATE}\n}}\n\n\
             {ORIGINAL_DISK_REFRESH_RESULT}\n"
    )
}

#[test]
fn refreshers_current_upstream_form_is_patched() {
    let patched = patch_refreshers(&upstream_refreshers()).expect("patch");
    assert!(patched.contains(REFRESH_UPDATE_MARKER));
    assert!(patched.contains("const activityStyle = getDiskUsagePercentStyle(activityPercent);"));
    assert!(patched.contains(ACTIVITY_HELPER_MARKER));
    assert!(patched.contains(COLOR_HELPER_MARKER));
    assert!(patched.contains("devicePath: device.device,"));
    // The template literals must survive verbatim, not be eaten as regex
    // capture-group references.
    assert!(patched
        .contains(r#"`${indicator._getValueFixed(diskSpaceUsageDisplay.value, "diskSpace")}`"#));
    assert!(patched.contains("const primaryStyle = getDiskFreeSpaceStyle("));
    assert!(patched.contains("entry.availableBytes + entry.usedBytes"));
    // The stale upstream display block must not be left behind.
    assert!(!patched.contains("monitor: indicator._diskSpaceMonitor,"));
}

#[test]
fn refreshers_legacy_upstream_form_is_patched() {
    let legacy = format!(
        "{REFRESH_FUNCTION_MARKER}\n{UPSTREAM_DISPLAY_BLOCK}{ORIGINAL_REFRESH_UPDATE}\n}}\n\n\
             {ORIGINAL_DISK_REFRESH_RESULT}\n"
    );
    let patched = patch_refreshers(&legacy).expect("patch");
    assert!(patched.contains(REFRESH_UPDATE_MARKER));
    assert!(patched.contains(DISK_ROW_KEY_MARKER));
    assert!(!patched.contains("monitor: indicator._diskSpaceMonitor,"));
}

#[test]
fn refreshers_patch_is_idempotent() {
    let once = patch_refreshers(&upstream_refreshers()).expect("first");
    let twice = patch_refreshers(&once).expect("second");
    assert_eq!(once, twice);
}

#[test]
fn refreshers_installed_usage_percent_style_migrates_to_capacity_scaled_free_space() {
    let old_primary_style =
        r#"          const primaryStyle = getDiskUsagePercentStyle(entry.usedPercent);"#;
    let new_primary_style = r#"          const primaryStyle = getDiskFreeSpaceStyle(
            entry.availableBytes,
            entry.availableBytes + entry.usedBytes
          );"#;
    let old_refresh = FIXED_REFRESH_UPDATE.replacen(new_primary_style, old_primary_style, 1);
    let source = format!(
            "{DISK_USAGE_STYLE_HELPER}\n\n{DISK_ACTIVITY_HELPER_BODY}\n\n{REFRESH_FUNCTION_MARKER}\n{old_refresh}\n}}\n\n{FIXED_DISK_REFRESH_RESULT}\n"
        );

    let patched = patch_refreshers(&source).expect("migrate installed form");
    assert!(patched.contains(new_primary_style));
    assert!(!patched.contains(old_primary_style));
    assert!(patched.contains(DISK_FREE_SPACE_STYLE_HELPER));
}

#[test]
fn refreshers_older_patched_forms_converge() {
    for older in [
        BROKEN_PATCHED_REFRESH_UPDATE,
        SPACE_USED_PATCHED_REFRESH_UPDATE,
        ACTIVITY_PERCENT_FREE_GB_REFRESH_UPDATE,
        FREE_GB_PRIMARY_ACTIVITY_REFRESH_UPDATE,
        USED_GB_ACTIVITY_REFRESH_UPDATE,
    ] {
        let source =
            format!("{REFRESH_FUNCTION_MARKER}\n{older}\n}}\n\n{ORIGINAL_DISK_REFRESH_RESULT}\n");
        let patched = patch_refreshers(&source).expect("patch older form");
        assert!(
            patched.contains(REFRESH_UPDATE_MARKER),
            "older form was not migrated"
        );
        assert!(patched.contains(ACTIVITY_HELPER_MARKER));
        assert!(patched.contains(ACTIVITY_HELPER_CURRENT_MARKER));
        assert!(patched.contains(DISK_ROW_KEY_MARKER));
        assert!(
            patched.contains("const activityStyle = getDiskUsagePercentStyle(activityPercent);")
        );
    }
}

#[test]
fn refreshers_missing_target_fails_fast() {
    assert!(patch_refreshers("// unrelated").is_err());
}

#[test]
fn muddy_gradient_is_brightened() {
    let muddy = "function getDiskUsagePercentStyle(value) {\n  const ratio = Math.max(0, Math.min(1, value / 100));\n  const red = Math.round(255 * ratio);\n  const green = Math.round(255 * (1 - ratio));\n}";
    let migrated = migrate_disk_usage_style_gradient(muddy);
    assert!(migrated.contains("ratio <= 0.5 ? Math.round(510 * ratio) : 255"));
    assert_eq!(migrate_disk_usage_style_gradient(&migrated), migrated);
}

#[test]
fn colour_helper_alone_is_injected_next_to_the_activity_helper() {
    let source = format!("{DISK_ACTIVITY_HELPER_BODY}\n");
    let patched = ensure_disk_activity_helper(&source).expect("helper");
    assert!(patched.contains(COLOR_HELPER_MARKER));
    assert!(patched.contains(FREE_SPACE_COLOR_HELPER_MARKER));
    assert!(patched.find(COLOR_HELPER_MARKER) < patched.find(ACTIVITY_HELPER_MARKER));
}

#[test]
fn stale_activity_helper_is_upgraded_with_lvm_mapper_resolution() {
    let legacy = DISK_ACTIVITY_HELPER_BODY.replacen(
        r#"    const diskName = filesystem.replace(/^\/dev\//, "");
    const names = [diskName];
    // LVM/mapper paths show as /dev/mapper/foo while diskstats uses dm-N.
    try {
      const linkTarget = GLib.file_read_link(filesystem);
      if (linkTarget) {
        const base = String(linkTarget).replace(/^.*\//, "");
        if (base && !names.includes(base)) {
          names.push(base);
        }
      }
    } catch (_linkError) {
      // Not a symlink — keep the basename match only.
    }

    const diskStatsLine = new TextDecoder()
      .decode(diskStatsContents)
      .split("\n")
      .map((line) => line.trim().split(/\s+/))
      .find((fields) => fields.length >= 13 && names.includes(fields[2]));"#,
        r#"    const diskName = filesystem.replace(/^\/dev\//, "");
    const diskStatsLine = new TextDecoder()
      .decode(diskStatsContents)
      .split("\n")
      .map((line) => line.trim().split(/\s+/))
      .find((fields) => fields.length >= 13 && fields[2] === diskName);"#,
        1,
    );
    assert!(!legacy.contains(ACTIVITY_HELPER_CURRENT_MARKER));
    let source = format!("{DISK_USAGE_STYLE_HELPER}\n\n{legacy}\n");
    let patched = ensure_disk_activity_helper(&source).expect("upgrade");
    assert!(patched.contains(ACTIVITY_HELPER_CURRENT_MARKER));
    assert!(patched.contains("names.includes(fields[2])"));
    let twice = ensure_disk_activity_helper(&patched).expect("idempotent");
    assert_eq!(patched, twice);
}

#[test]
fn activity_helper_is_upgraded_even_when_current_marker_is_already_present() {
    // The LVM/mapper marker is present (so the old marker-only check would
    // short-circuit), but the body still differs from the current form in
    // some other way (a reworded comment here) — it must still be
    // replaced with the exact current body.
    let stale_body = DISK_ACTIVITY_HELPER_BODY.replacen(
        "// LVM/mapper paths show as /dev/mapper/foo while diskstats uses dm-N.",
        "// LVM/mapper paths show as /dev/mapper/foo while diskstats uses dm-N (old wording).",
        1,
    );
    assert!(stale_body.contains(ACTIVITY_HELPER_CURRENT_MARKER));
    assert_ne!(stale_body, DISK_ACTIVITY_HELPER_BODY);

    let source = format!("{DISK_USAGE_STYLE_HELPER}\n\n{stale_body}\n");
    let patched = ensure_disk_activity_helper(&source).expect("upgrade");
    assert!(patched.contains(DISK_ACTIVITY_HELPER_BODY));
    assert!(!patched.contains("(old wording)"));
    let twice = ensure_disk_activity_helper(&patched).expect("idempotent");
    assert_eq!(patched, twice);
}

#[test]
fn helpers_are_prepended_when_no_anchor_exists() {
    let patched = ensure_disk_activity_helper("// nothing here\n").expect("prepend");
    assert!(patched.starts_with(COLOR_HELPER_MARKER));
    assert!(patched.ends_with("// nothing here\n"));
}

// ── extension.js ─────────────────────────────────────────────────────

#[test]
fn extension_disk_rows_are_keyed_by_mount_point() {
    let patched = patch_extension(ORIGINAL_EXTENSION_DISK_LIST).expect("patch");
    assert!(patched.contains(EXTENSION_DISK_KEY_MARKER));
    let twice = patch_extension(&patched).expect("second");
    assert_eq!(patched, twice);
}

#[test]
fn extension_missing_target_fails_fast() {
    assert!(patch_extension("// unrelated").is_err());
}

// ── End-to-end ───────────────────────────────────────────────────────

fn extension_tree() -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("temp dir");
    fs::create_dir_all(dir.path().join("panel")).expect("panel dir");
    fs::create_dir_all(dir.path().join("services")).expect("services dir");
    fs::write(
        dir.path().join("panel/containers.js"),
        format!("{ORIGINAL_DISK_CONTAINER}\n"),
    )
    .expect("containers.js");
    fs::write(
        dir.path().join("services/refreshers.js"),
        upstream_refreshers(),
    )
    .expect("refreshers.js");
    fs::write(
        dir.path().join("extension.js"),
        format!("{ORIGINAL_EXTENSION_DISK_LIST}\n"),
    )
    .expect("extension.js");
    dir
}

#[test]
fn run_patches_all_three_files_idempotently() {
    let dir = extension_tree();
    let containers = dir.path().join("panel/containers.js");
    assert_eq!(run(&containers), 0);

    let read_all = || {
        (
            fs::read_to_string(&containers).expect("containers"),
            fs::read_to_string(dir.path().join("services/refreshers.js")).expect("refreshers"),
            fs::read_to_string(dir.path().join("extension.js")).expect("extension"),
        )
    };
    let first = read_all();
    assert!(first.0.contains(DISK_CONTAINER_MARKER));
    assert!(first.1.contains(REFRESH_UPDATE_MARKER));
    assert!(first.2.contains(EXTENSION_DISK_KEY_MARKER));

    assert_eq!(run(&containers), 0);
    assert_eq!(first, read_all());
}

#[test]
fn run_reports_a_missing_refreshers_file() {
    let dir = tempfile::tempdir().expect("temp dir");
    fs::create_dir_all(dir.path().join("panel")).expect("panel dir");
    let containers = dir.path().join("panel/containers.js");
    let original = format!("{ORIGINAL_DISK_CONTAINER}\n");
    fs::write(&containers, &original).expect("write");
    assert_eq!(run(&containers), 1);
    assert_eq!(
        fs::read_to_string(&containers).expect("read"),
        original,
        "containers.js must stay untouched when refreshers.js is missing"
    );
}

#[test]
fn run_reports_a_missing_containers_file() {
    assert_eq!(run(Path::new("/nonexistent/panel/containers.js")), 1);
}

#[test]
fn run_reports_a_missing_extension_file() {
    let dir = tempfile::tempdir().expect("temp dir");
    fs::create_dir_all(dir.path().join("panel")).expect("panel dir");
    fs::create_dir_all(dir.path().join("services")).expect("services dir");
    let containers = dir.path().join("panel/containers.js");
    let containers_original = format!("{ORIGINAL_DISK_CONTAINER}\n");
    fs::write(&containers, &containers_original).expect("write containers.js");
    let refreshers = dir.path().join("services/refreshers.js");
    let refreshers_original = upstream_refreshers();
    fs::write(&refreshers, &refreshers_original).expect("write refreshers.js");
    // extension.js intentionally absent.

    assert_eq!(run(&containers), 1);
    assert_eq!(
        fs::read_to_string(&containers).expect("read"),
        containers_original,
        "containers.js must stay untouched when extension.js is missing"
    );
    assert_eq!(
        fs::read_to_string(&refreshers).expect("read"),
        refreshers_original,
        "refreshers.js must stay untouched when extension.js is missing"
    );
    assert!(!dir.path().join("extension.js").exists());
}
