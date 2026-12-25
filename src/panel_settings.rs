//! Apply Resource Monitor GSettings to an installed extension.
//!
//! Owns the installer's core defaults, the reserved value widths and the
//! refresh interval. The Bash installer owns the saved user choices.
use std::path::Path;

use clap::ValueEnum;

use crate::logging;
use crate::patch_refresh::sync_user_schemas;
use crate::report_cuda::get_gpu_devices;
use crate::settings::{apply_settings, format_gsettings_list, gsettings_set};
use crate::{configure, SCHEMA};

/// Defaults that give every reading one fixed place in the panel. Wi-Fi stays
/// hidden so the network reading is not shown twice.
const CORE_SETTINGS: &[(&str, &str)] = &[
    ("extensionposition", "'right'"),
    ("displaymode", "'primary'"),
    ("iconsstatus", "true"),
    (
        "itemsposition",
        "['cpu', 'ram', 'stats', 'space', 'wlan', 'gpu', 'eth']",
    ),
    ("cpustatus", "true"),
    ("cpufrequencystatus", "false"),
    ("cpuloadaveragestatus", "false"),
    ("ramstatus", "true"),
    ("ramunit", "'numeric'"),
    ("rammonitor", "'used'"),
    ("swapstatus", "false"),
    ("diskstatsstatus", "false"),
    ("diskspacestatus", "true"),
    ("netethstatus", "true"),
    ("netunit", "'bits'"),
    ("netunitmeasure", "'m'"),
    ("netwlanstatus", "false"),
    ("netautohidestatus", "true"),
    ("gpustatus", "true"),
    ("gpumemoryunit", "'numeric'"),
    ("gpumemoryunitmeasure", "'auto'"),
    ("gpumemorymonitor", "'used'"),
    ("gpudisplaydevicename", "false"),
];

/// Value widths as (setting, stable width), measured in the panel font at the
/// widest expected reading: CPU 0-100, RAM GB, free disk GB, download|upload
/// and GPU usage. Compact mode sets them all to 0.
const WIDTHS: &[(&str, u8)] = &[
    ("cpuwidth", 24),
    ("ramwidth", 20),
    ("diskspacewidth", 36),
    ("netethwidth", 60),
    ("gpuwidth", 24),
];

/// Whether values keep a reserved width.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Spacing {
    /// Reserve the widest expected value so the panel does not move.
    Stable,
    /// Use the least space and let the panel move as digits change.
    Compact,
}

/// Apply settings in order, continuing after a rejected one.
/// Parameters: extension_dir - installed extension; values - setting names and GVariant text.
/// Returns: true when every setting was accepted.
fn apply_all(extension_dir: &Path, values: &[(&str, &str)]) -> bool {
    logging::debug(format!("apply_all count={}", values.len()));
    let schemas = extension_dir.join("schemas");
    let schemas = schemas.to_string_lossy();
    values.iter().fold(true, |applied, (key, value)| {
        apply_settings(&gsettings_set(&schemas, SCHEMA, key, value)) && applied
    })
}

/// Reserve or release the width of every value.
/// Parameters: extension_dir - installed extension; spacing - requested mode.
/// Returns: true when every width was accepted.
pub fn apply_widths(extension_dir: &Path, spacing: Spacing) -> bool {
    logging::info(format!("apply-panel-widths spacing={spacing:?}"));
    WIDTHS.iter().fold(true, |applied, (key, stable)| {
        let width = match spacing {
            Spacing::Stable => stable.to_string(),
            Spacing::Compact => "0".to_string(),
        };
        apply_all(extension_dir, &[(key, &width)]) && applied
    })
}

/// List the NVIDIA GPUs, clearing old entries when the query fails.
/// Parameters: extension_dir - installed extension.
/// Returns: true when the list was written.
fn apply_gpu_devices(extension_dir: &Path) -> bool {
    logging::debug("apply_gpu_devices");
    let devices = get_gpu_devices().unwrap_or_else(|err| {
        logging::warn(format!("GPU query failed: {err}"));
        eprintln!("WARN: could not list GPUs ({err}); clearing gpudeviceslist.");
        Vec::new()
    });
    if devices.is_empty() {
        println!("No NVIDIA GPU listed; Resource Monitor GPU list set empty.");
    }
    apply_all(
        extension_dir,
        &[("gpudeviceslist", &format_gsettings_list(&devices))],
    )
}

/// Apply every core default to a freshly published extension.
/// Parameters: extension_dir - installed extension; spacing - saved spacing mode.
/// Returns: true when every setting was accepted.
pub fn apply_core(extension_dir: &Path, spacing: Spacing) -> bool {
    logging::info(format!("apply_core dir={}", extension_dir.display()));
    let schemas = extension_dir.join("schemas");
    let core = apply_all(extension_dir, CORE_SETTINGS);
    let disks = configure::run(false, true, false, false, Some(schemas)) == 0;
    let widths = apply_widths(extension_dir, spacing);
    let gpus = apply_gpu_devices(extension_dir);
    core && disks && widths && gpus
}

/// Set the live refresh interval after refreshing the user's schema copy.
/// Parameters: extension_dir - installed extension; milliseconds - validated interval.
/// Returns: process exit code, 0 when the interval was accepted.
pub fn run_refresh_interval(extension_dir: &Path, milliseconds: u32) -> i32 {
    logging::info(format!("apply-refresh-interval ms={milliseconds}"));
    if let Err(err) = sync_user_schemas(&extension_dir.join("schemas")) {
        logging::error(&err);
        eprintln!("ERROR: {err}");
        return 1;
    }
    let seconds = format!("{}.{:03}", milliseconds / 1000, milliseconds % 1000);
    i32::from(!apply_all(extension_dir, &[("refreshtime", &seconds)]))
}
