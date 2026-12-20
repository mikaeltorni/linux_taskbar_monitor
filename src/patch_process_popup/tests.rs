use super::patch::*;
use super::run::run;
use super::snippets::*;
use super::template::*;
use std::fs;

fn upstream() -> String {
    format!(
        "{PANEL_MENU_IMPORT}\n\n\
             {OLD_INIT_TAIL}\n\
             {OLD_DESTROY_HEAD}\n\
             {CLICK_MANAGER_ANCHOR}\n\
             {OLD_CLICK}\n\
             {OLD_KEY}\n\
             const tooltip = {OLD_TOOLTIP};\n"
    )
}

fn patched_upstream() -> String {
    let (patched, changed) =
        patch_extension_js(&upstream(), DEFAULT_WINDOW_MINUTES).expect("patch");
    assert!(changed);
    patched
}

#[test]
fn injected_methods_carry_the_idempotence_marker() {
    assert!(METHODS_START.contains(MARKER));
    assert!(METHODS_TEMPLATE.starts_with(METHODS_START));
    assert!(METHODS_TEMPLATE.ends_with("    }\n\n"));
}

#[test]
fn injected_methods_keep_javascript_escapes_literal() {
    // These must reach extension.js as backslash escapes for GJS to parse.
    assert!(METHODS_TEMPLATE.contains(r#"stdout.split("\n")"#));
    assert!(METHODS_TEMPLATE.contains(r"line.trim().split(/\s+/)"));
    assert!(METHODS_TEMPLATE.contains(r"/^\s/.test(line)"));
    assert!(METHODS_TEMPLATE.contains(r"/MemTotal:\s+(\d+)/"));
    assert!(METHODS_TEMPLATE.contains(r"/bytes_sent:(\d+)/"));
    assert!(METHODS_TEMPLATE.contains("`[Resource_Monitor] Top-users sampling failed: ${error}`"));
}

#[test]
fn every_requested_metric_has_its_own_section() {
    // CPU, RAM, disk *usage* (IO, never free space), network, GPU usage and
    // GPU VRAM each get their own top-users list.
    for metric in ["cpu", "ram", "disk", "net", "gpu", "vram"] {
        assert!(
            METHODS_TEMPLATE.contains(&format!("metric: \"{metric}\",")),
            "{metric} section missing"
        );
    }
    assert!(METHODS_TEMPLATE.contains(r#"_("Disk usage")"#));
    assert!(METHODS_TEMPLATE.contains(r#"_("GPU usage")"#));
    assert!(METHODS_TEMPLATE.contains(r#"_("GPU VRAM")"#));
    assert!(METHODS_TEMPLATE.contains(r#"_("Network")"#));
    // Disk rows are IO rate, not capacity: no free/total-space maths here.
    assert!(!METHODS_TEMPLATE.contains("availableBytes"));
}

#[test]
fn every_row_carries_a_live_column_beside_the_average() {
    assert_top_row_formatter_owns_both_columns();
    assert_header_names_the_now_and_avg_columns();
    assert_rows_stay_ranked_by_the_average();
}

/// Assert that one formatter owns both row columns, so an in-place live
/// repaint cannot drift out of alignment with the row the initial render
/// produced.
/// # Arguments
/// None.
/// # Returns
/// Nothing; panics when either assertion fails.
fn assert_top_row_formatter_owns_both_columns() {
    assert!(METHODS_TEMPLATE.contains("_topRowText(label, current, average, format) {"));
    assert!(
        METHODS_TEMPLATE.contains(r#"${label.padEnd(19)}${format(current).padStart(11)}${format("#)
    );
}

/// Assert that the section header names the two columns.
/// # Arguments
/// None.
/// # Returns
/// Nothing; panics when the header assertion fails.
fn assert_header_names_the_now_and_avg_columns() {
    assert!(METHODS_TEMPLATE.contains(r#"_("now").padStart(11)}${_("avg").padStart(11)}"#));
}

/// Assert that rows stay ranked by the average, so their order holds still
/// while the live column ticks underneath.
/// # Arguments
/// None.
/// # Returns
/// Nothing; panics when the ranking assertion fails.
fn assert_rows_stay_ranked_by_the_average() {
    assert!(METHODS_TEMPLATE.contains(".sort((a, b) => b[1] - a[1])"));
}

#[test]
fn live_column_has_its_own_refresh_interval() {
    // The popup paces itself; it must not read the panel's refresh-time.
    assert!(!METHODS_TEMPLATE.contains("this._refreshTime"));
    // U2TSSM_LIVE_MS is read live, inside the documented bounds, and falls
    // back to the default this module documents.
    assert!(METHODS_TEMPLATE.contains(r#"GLib.getenv("U2TSSM_LIVE_MS")"#));
    assert!(METHODS_TEMPLATE
        .contains("if (Number.isFinite(parsed) && parsed >= 100 && parsed <= 60000) {"));
    assert!(METHODS_TEMPLATE.contains("      return 1000;\n"));
    assert!(METHODS_TEMPLATE.contains("this._topLiveIntervalMs(),"));
    // Started on open and stopped on close, on destroy, and by the tick
    // itself when the menu closed without going through the toggle.
    assert!(METHODS_TEMPLATE.contains("this._topLiveStart();"));
    assert!(METHODS_TEMPLATE.contains("this._topLiveStop();"));
    assert!(METHODS_TEMPLATE.contains("if (this._destroyed || !this.menu || !this.menu.isOpen) {"));
    // Repaint the existing rows; never rebuild the menu under the pointer.
    assert!(METHODS_TEMPLATE.contains("item.label.set_text("));
    assert!(!METHODS_TEMPLATE.contains("this.menu.removeAll();\n      this._topRender"));
}

#[test]
fn live_sampling_never_feeds_the_rolling_averages() {
    // Contributing the extra live runs would weight every average towards
    // whenever the popup happened to be open.
    assert!(METHODS_TEMPLATE.contains("this._topSampleGpu(false);"));
    assert!(METHODS_TEMPLATE.contains("this._topSampleNetwork(false);"));
    // The 10 s bucket tick keeps the feeding default.
    assert!(METHODS_TEMPLATE
        .contains("        this._topSampleGpu();\n        this._topSampleNetwork();"));
    // A bucket sample requested while a live run is in flight is handed to
    // the next run to complete instead of being dropped.
    for pending in ["_topGpuFeedPending", "_topNetFeedPending"] {
        assert!(
            METHODS_TEMPLATE.contains(&format!("this.{pending} = true;")),
            "{pending} is never requested"
        );
        assert!(
            METHODS_TEMPLATE.contains(&format!("this.{pending} = false;")),
            "{pending} is never consumed"
        );
    }
}

#[test]
fn live_sampling_sweeps_every_process() {
    // Ranking by the current reading only works if the sweep behind it can
    // see a process that has no history yet, so the live pass must reuse
    // the full walker rather than filter down to the rows already shown.
    assert!(METHODS_TEMPLATE.contains("this._topBeginWalk(true);"));
    assert!(METHODS_TEMPLATE.contains("this._topBeginWalk(false);"));
    assert!(!METHODS_TEMPLATE.contains("wanted.has(name)"));
    // It keeps delta state of its own rather than disturbing the sampler's.
    assert!(METHODS_TEMPLATE.contains("this._topLivePrev = walk.current;"));
    assert!(METHODS_TEMPLATE.contains("this._topLiveProc = walk.totals;"));
    assert!(METHODS_TEMPLATE.contains("this._topProcPrev = walk.current;"));
}

#[test]
fn rows_are_ranked_by_the_live_reading() {
    // The whole point of the change: order follows "now", not "avg".
    assert!(METHODS_TEMPLATE.contains("_topRankLive(metric) {"));
    assert!(METHODS_TEMPLATE.contains("const value = this._topLiveValue(name, metric);"));
    assert!(METHODS_TEMPLATE.contains("return ranked\n        .sort((a, b) => b[1] - a[1])"));
    // Re-ranking must not rebuild the menu under the pointer: the rows are
    // fixed slots the renderer rewrites.
    assert!(METHODS_TEMPLATE.contains("slots.push(item);"));
    // One ranking path serves the first paint and every later tick.
    assert!(METHODS_TEMPLATE.contains("      this._topRenderLiveValues();\n    }"));
}

#[test]
fn row_count_is_configurable_globally_and_per_metric() {
    // The per-metric variable wins over the global one, and both are read
    // from the environment on open like U2TSSM_LIVE_MS.
    assert!(METHODS_TEMPLATE.contains("_topRowCount(metric) {"));
    assert!(METHODS_TEMPLATE.contains("this._topEnvRowCount(`U2TSSM_ROWS_${name}`)"));
    assert!(METHODS_TEMPLATE
        .contains(r#"return perMetric ?? this._topEnvRowCount("U2TSSM_ROWS") ?? 5;"#));
    assert!(METHODS_TEMPLATE.contains("const raw = GLib.getenv(variable);"));
    // Out-of-range and unparsable values fall back instead of emptying a
    // section, and the bound keeps the popup off the screen edge.
    assert!(
        METHODS_TEMPLATE.contains("if (Number.isFinite(parsed) && parsed >= 1 && parsed <= 20) {")
    );
    // Ranking and slot building must ask about the same metric, or a
    // section would rank more processes than it has rows.
    assert!(METHODS_TEMPLATE.contains(".slice(0, this._topRowCount(metric));"));
    assert!(METHODS_TEMPLATE.contains(".slice(0, this._topRowCount(metric))\n"));
    assert!(
        METHODS_TEMPLATE.contains("for (let i = 0; i < this._topRowCount(section.metric); i++) {")
    );
    assert!(!METHODS_TEMPLATE.contains("_topRowCount()"));
}

#[test]
fn sections_keep_their_height_when_nothing_is_active() {
    // Spare rows are written, never hidden — hiding them is what made the
    // popup jump vertically when a metric went quiet.
    assert!(!METHODS_TEMPLATE.contains("visible = false"));
    assert!(!METHODS_TEMPLATE.contains("visible = true"));
    assert!(METHODS_TEMPLATE
        .contains("item.label.set_text(this._topPlaceholderRowText(i, names.length));"));
    // A blank spare row still has to occupy a line.
    assert!(METHODS_TEMPLATE.contains("      return \" \";\n"));
    assert!(METHODS_TEMPLATE.contains(r#"new PopupMenu.PopupMenuItem(" ", { reactive: false })"#));
    // A section that ranked nothing says so in its own first row instead
    // of through an extra item that appears and disappears.
    assert!(METHODS_TEMPLATE.contains("if (index === 0 && ranked === 0) {"));
    assert!(!METHODS_TEMPLATE.contains("No data yet."));
    assert!(!METHODS_TEMPLATE.contains("section.empty"));
}

#[test]
fn live_readings_decay_to_zero_instead_of_sticking() {
    // A process that stopped using the GPU or network must not keep
    // showing the last value it was seen with.
    assert!(METHODS_TEMPLATE.contains("_topLiveMerge(values, keys) {"));
    assert!(METHODS_TEMPLATE.contains("if (!values.has(name)) {"));
    assert!(METHODS_TEMPLATE.contains(r#"this._topLiveMerge(live, ["gpu", "vram"]);"#));
    assert!(METHODS_TEMPLATE.contains(r#"this._topLiveMerge(live, ["net"]);"#));
    // The live store is bounded exactly like the buckets are.
    assert!(METHODS_TEMPLATE.contains("if (store.size >= 256) {"));
}

#[test]
fn applies_every_edit_to_upstream_source() {
    let patched = patched_upstream();
    assert!(patched.contains(POPUP_MENU_IMPORT));
    assert!(patched.contains(MARKER));
    assert!(patched.contains(NEW_CLICK));
    assert!(patched.contains(NEW_KEY));
    assert!(patched.contains(NEW_TOOLTIP));
    assert!(patched.contains(NEW_INIT_TAIL));
    assert!(patched.contains(NEW_DESTROY_HEAD));
    assert!(!patched.contains("this._launchPrimaryAction();"));
    // The methods must land immediately before _clickManager.
    let methods_at = patched.find(MARKER).expect("marker");
    let anchor_at = patched.find(CLICK_MANAGER_ANCHOR).expect("anchor");
    assert!(methods_at < anchor_at);
}

#[test]
fn sampler_is_started_in_init_and_stopped_in_destroy() {
    // Without both hooks the popup would either have no history to show or
    // would keep a GLib timeout alive across an extension disable.
    let patched = patched_upstream();
    assert_eq!(patched.matches("this._topUsersStart();").count(), 1);
    assert_eq!(patched.matches("this._topUsersStop();").count(), 1);
    assert!(patched.contains("    _topUsersStart() {"));
    assert!(patched.contains("    _topUsersStop() {"));
}

#[test]
fn only_one_toggle_owner_survives_the_patch() {
    let patched = patched_upstream();
    // vfunc_event is the sole click-driven toggle: _clickManager's
    // left-click case must no longer call _toggleProcessMenu, otherwise the
    // two toggles cancel out and the popup stops opening (see module docs).
    assert!(patched.contains("    vfunc_event(event) {"));
    assert_eq!(patched.matches("this._toggleProcessMenu();").count(), 2);
    let click_at = patched.find(NEW_CLICK).expect("left-click case");
    let key_at = patched.find(NEW_KEY).expect("key case");
    assert!(!patched[click_at..key_at].contains("_toggleProcessMenu"));
}

#[test]
fn vfunc_event_toggles_only_for_primary_press() {
    // Right-click must reach _clickManager's preferences case without the
    // base-class toggle leaving a stray popup open behind the dialog.
    assert!(METHODS_TEMPLATE.contains("type === Clutter.EventType.TOUCH_BEGIN"));
    assert!(METHODS_TEMPLATE
        .contains("(type === Clutter.EventType.BUTTON_PRESS && event.get_button() === 1)"));
    assert!(METHODS_TEMPLATE.contains("return Clutter.EVENT_PROPAGATE;"));
}

#[test]
fn window_minutes_is_baked_into_the_injected_source() {
    let (patched, _) = patch_extension_js(&upstream(), 90).expect("patch");
    assert!(patched.contains("const patchedMinutes = 90;"));
    assert!(!patched.contains(WINDOW_PLACEHOLDER));
    // The live override keeps the documented name and bounds.
    assert!(patched.contains(r#"GLib.getenv("U2TSSM")"#));
    assert!(patched.contains(&format!("parsed <= {MAX_WINDOW_MINUTES}")));
}

#[test]
fn reconfiguring_the_window_rewrites_an_installed_body() {
    let (sixty, _) = patch_extension_js(&upstream(), 60).expect("patch");
    let (ninety, changed) = patch_extension_js(&sixty, 90).expect("reconfigure");
    assert!(changed);
    assert!(ninety.contains("const patchedMinutes = 90;"));
    assert!(!ninety.contains("const patchedMinutes = 60;"));
    // One block, not two: the rewrite replaces rather than appends.
    assert_eq!(ninety.matches(METHODS_START).count(), 1);
}

#[test]
fn out_of_range_windows_are_rejected() {
    assert!(matches!(
        patch_extension_js(&upstream(), 0),
        Err(ProcessPopupError::WindowOutOfRange)
    ));
    assert!(matches!(
        patch_extension_js(&upstream(), MAX_WINDOW_MINUTES + 1),
        Err(ProcessPopupError::WindowOutOfRange)
    ));
}

#[test]
fn re_running_the_patch_changes_nothing() {
    let once = patched_upstream();
    let (twice, changed) = patch_extension_js(&once, DEFAULT_WINDOW_MINUTES).expect("second");
    assert!(!changed);
    assert_eq!(once, twice);
}

#[test]
fn first_generation_install_is_upgraded_in_place() {
    // An installed tree carrying the old header, the double-toggling click
    // case and the old tooltip must converge on the current shape without
    // gaining a duplicated method block.
    let legacy = format!(
        "{PANEL_MENU_IMPORT}\n{POPUP_MENU_IMPORT}\n\n\
             {NEW_INIT_TAIL}\n\
             {NEW_DESTROY_HEAD}\n\
             {LEGACY_METHODS_START}\n    // stale body\n\
             {CLICK_MANAGER_ANCHOR}\n\
             {LEGACY_CLICK}\n\
             {NEW_KEY}\n\
             const tooltip = {LEGACY_TOOLTIP};\n"
    );
    let (upgraded, changed) = patch_extension_js(&legacy, DEFAULT_WINDOW_MINUTES).expect("upgrade");
    assert!(changed);
    assert!(upgraded.contains(NEW_CLICK));
    assert!(upgraded.contains(NEW_TOOLTIP));
    assert!(!upgraded.contains(LEGACY_CLICK));
    assert!(!upgraded.contains(LEGACY_TOOLTIP));
    assert!(!upgraded.contains(LEGACY_METHODS_START));
    assert!(!upgraded.contains("// stale body"));
    assert_eq!(upgraded.matches(METHODS_START).count(), 1);

    let (again, changed_again) =
        patch_extension_js(&upgraded, DEFAULT_WINDOW_MINUTES).expect("idempotent");
    assert!(!changed_again);
    assert_eq!(upgraded, again);
}

#[test]
fn missing_panel_menu_import_fails_fast() {
    assert!(matches!(
        patch_extension_js("// unrelated", DEFAULT_WINDOW_MINUTES),
        Err(ProcessPopupError::MissingPanelMenuImport)
    ));
}

#[test]
fn missing_click_manager_fails_fast() {
    assert!(matches!(
        patch_extension_js(PANEL_MENU_IMPORT, DEFAULT_WINDOW_MINUTES),
        Err(ProcessPopupError::MissingClickManager)
    ));
}

#[test]
fn missing_click_and_key_cases_fail_fast() {
    let no_click = format!("{PANEL_MENU_IMPORT}\n{CLICK_MANAGER_ANCHOR}\n{OLD_KEY}\n");
    assert!(matches!(
        patch_extension_js(&no_click, DEFAULT_WINDOW_MINUTES),
        Err(ProcessPopupError::MissingLeftClickCase)
    ));

    let no_key = format!("{PANEL_MENU_IMPORT}\n{CLICK_MANAGER_ANCHOR}\n{OLD_CLICK}\n");
    assert!(matches!(
        patch_extension_js(&no_key, DEFAULT_WINDOW_MINUTES),
        Err(ProcessPopupError::MissingKeyboardCase)
    ));
}

#[test]
fn missing_sampler_hooks_fail_fast() {
    let no_init = format!(
        "{PANEL_MENU_IMPORT}\n{CLICK_MANAGER_ANCHOR}\n{OLD_CLICK}\n{OLD_KEY}\n\
             const tooltip = {OLD_TOOLTIP};\n"
    );
    assert!(matches!(
        patch_extension_js(&no_init, DEFAULT_WINDOW_MINUTES),
        Err(ProcessPopupError::MissingInitHook)
    ));

    let no_destroy = format!(
        "{PANEL_MENU_IMPORT}\n{OLD_INIT_TAIL}\n{CLICK_MANAGER_ANCHOR}\n\
             {OLD_CLICK}\n{OLD_KEY}\nconst tooltip = {OLD_TOOLTIP};\n"
    );
    assert!(matches!(
        patch_extension_js(&no_destroy, DEFAULT_WINDOW_MINUTES),
        Err(ProcessPopupError::MissingDestroyHook)
    ));
}

#[test]
fn run_is_idempotent_on_disk() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("extension.js");
    fs::write(&path, upstream()).expect("write");
    assert_eq!(run(&path, DEFAULT_WINDOW_MINUTES), 0);
    let first = fs::read_to_string(&path).expect("read");
    assert_eq!(run(&path, DEFAULT_WINDOW_MINUTES), 0);
    assert_eq!(first, fs::read_to_string(&path).expect("read"));
}

#[test]
fn run_rejects_an_out_of_range_window() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("extension.js");
    fs::write(&path, upstream()).expect("write");
    assert_eq!(run(&path, MAX_WINDOW_MINUTES + 1), 1);
    assert_eq!(fs::read_to_string(&path).expect("read"), upstream());
}
