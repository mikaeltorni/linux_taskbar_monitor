//! Show the CPU temperature beside CPU usage when it nears its limit.
//!
//! Hooks the bundled `cpuHeat.js` module into an extracted Resource Monitor
//! tree. Every anchor is checked before any file is written, so an unsupported
//! upstream release leaves the tree untouched.
use std::path::Path;

use crate::logging;
use crate::patch_file::{patch_or_report, read_target};
use crate::patch_text::{insert_after_line, insert_before_line, write_atomic_batch};
use crate::patch_text::{PatchTargetMissing, Placement};

/// Degrees Celsius below the limit at which the temperature appears.
pub const DEFAULT_MARGIN: &str = "5";

const MODULE: &str = include_str!("patch_cpu_heat/cpuHeat.js");
const MARGIN_LINE: &str = "const installedMargin = 5;";
const IMPORT: &str = "import {installCpuHeat} from \"./cpuHeat.js\";\n";

/// Accept a whole number of degrees from 0 to 999.
/// Parameters: text - margin exactly as the user typed it.
/// Returns: the margin, or a message naming the accepted range.
pub fn parse_margin(text: &str) -> Result<u16, String> {
    logging::debug(format!("parse_margin text={text}"));
    if (1..=3).contains(&text.len()) && text.bytes().all(|byte| byte.is_ascii_digit()) {
        return text.parse().map_err(|err| format!("{err}"));
    }
    Err("TBM_CPU_TEMP_MARGIN_C must be 0–999 whole degrees Celsius".to_string())
}

/// Add the hidden temperature label before the CPU value.
/// Parameters: text - contents of `panel/mainGui.js`.
/// Returns: patched contents, or the missing anchor.
fn patch_gui(text: &str) -> Result<String, PatchTargetMissing> {
    logging::debug(format!("patch_gui bytes={}", text.len()));
    if text.contains("indicator._cpuHeat =") {
        return Ok(text.to_string());
    }
    let labelled = insert_before_line(
        text,
        "indicator._cpuValue = _createValueLabel(",
        "  indicator._cpuHeat = _createValueLabel(\"\");\n  indicator._cpuHeat.hide();\n",
    )?;
    insert_before_line(
        &labelled,
        "addChild(indicator._cpuValue);",
        "  addChild(indicator._cpuHeat);\n",
    )
}

/// Import the module and start it once the CPU sensors are known.
/// Parameters: text - contents of `extension.js`.
/// Returns: patched contents, or the missing anchor.
fn patch_extension(text: &str) -> Result<String, PatchTargetMissing> {
    logging::debug(format!("patch_extension bytes={}", text.len()));
    if text.contains("installCpuHeat(this, sensorPathByName)") {
        return Ok(text.to_string());
    }
    let hooked = insert_before_line(
        text,
        "if (sensorPathByName.size === 0)",
        "        void installCpuHeat(this, sensorPathByName);\n",
    )?;
    Ok(format!("{IMPORT}{hooked}"))
}

/// Refresh the temperature together with CPU usage.
/// Parameters: text - contents of `services/refreshers.js`.
/// Returns: patched contents, or the missing anchor.
fn patch_refreshers(text: &str) -> Result<String, PatchTargetMissing> {
    logging::debug(format!("patch_refreshers bytes={}", text.len()));
    if text.contains("indicator._refreshHeat?.()") {
        return Ok(text.to_string());
    }
    insert_after_line(
        text,
        "export function refreshCpuValue(indicator) {",
        "  indicator._refreshHeat?.();\n",
    )
}

/// Patch every file and install the module with the chosen margin.
/// Parameters: extension_dir - extracted extension; margin - degrees below the limit.
/// Returns: process exit code, 0 when patched and 1 after reporting a failure.
pub fn run(extension_dir: &Path, margin: u16) -> i32 {
    logging::info(format!(
        "patch-cpu-heat dir={} margin={margin}",
        extension_dir.display()
    ));
    let targets: [(&str, Placement); 3] = [
        ("panel/mainGui.js", patch_gui),
        ("extension.js", patch_extension),
        ("services/refreshers.js", patch_refreshers),
    ];
    let mut files = Vec::with_capacity(targets.len() + 1);
    for (name, transform) in targets {
        let path = extension_dir.join(name);
        let Some(text) = read_target(&path) else {
            return 1;
        };
        let Some(patched) = patch_or_report(transform(&text)) else {
            return 1;
        };
        files.push((path, patched));
    }
    // Shell does not inherit variables exported in the installer terminal, so
    // the margin is written into the module.
    let module = MODULE.replace(MARGIN_LINE, &format!("const installedMargin = {margin};"));
    files.push((extension_dir.join("cpuHeat.js"), module));
    if patch_or_report(write_atomic_batch(&files)).is_none() {
        return 1;
    }
    logging::debug("patch-cpu-heat status=0");
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// Accept the documented range only, including zero-padded input.
    /// Parameters: none.
    /// Returns: none after assertions pass.
    #[test]
    fn margin_is_a_whole_number_up_to_999() {
        for (text, expected) in [("0", 0), ("5", 5), ("010", 10), ("999", 999)] {
            assert_eq!(parse_margin(text), Ok(expected), "{text}");
        }
        for text in ["", "-1", "+5", "abc", "3;4", "5.5", "1000"] {
            assert!(parse_margin(text).is_err(), "{text}");
        }
    }

    /// Keep the margin line replaceable in the bundled module.
    /// Parameters: none.
    /// Returns: none after assertions pass.
    #[test]
    fn bundled_module_has_one_margin_line() {
        assert_eq!(MODULE.matches(MARGIN_LINE).count(), 1);
    }

    /// Leave every file alone when one anchor is missing.
    /// Parameters: none.
    /// Returns: none after assertions pass.
    #[test]
    fn missing_anchor_writes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("panel")).unwrap();
        fs::create_dir_all(dir.path().join("services")).unwrap();
        let gui = "indicator._cpuValue = _createValueLabel(x);\naddChild(indicator._cpuValue);\n";
        fs::write(dir.path().join("panel/mainGui.js"), gui).unwrap();
        fs::write(dir.path().join("extension.js"), "unrelated\n").unwrap();
        fs::write(dir.path().join("services/refreshers.js"), "unrelated\n").unwrap();
        assert_eq!(run(dir.path(), 5), 1);
        assert_eq!(
            fs::read_to_string(dir.path().join("panel/mainGui.js")).unwrap(),
            gui
        );
        assert!(!dir.path().join("cpuHeat.js").exists());
    }
}
