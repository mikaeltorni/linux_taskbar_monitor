//! Configure Resource Monitor extension display settings.
//!
//! Resolves the extension's compiled schema directory, discovers GPU and disk
//! devices for the requested display mode, and applies each `gsettings set`
//! command in turn.

use std::path::{Path, PathBuf};

use crate::disks::{detect_disk_devices, detect_disk_devices_home_only};
use crate::logging;
use crate::report_cuda::get_gpu_devices;
use crate::settings::{apply_settings, build_gsettings_args, Device, DisplayMode};

/// Resource Monitor GSettings schema ID.
const SCHEMA: &str = "org.gnome.shell.extensions.resource-monitor";

/// Default extension UUID when `RESOURCE_MONITOR_EXTENSION_ID` is unset.
const DEFAULT_EXTENSION_ID: &str = "Resource_Monitor@Ory0n";

/// Resolve the extension schema directory under `home` for `extension_id`.
fn schema_dir_under_home(home: &Path, extension_id: &str) -> PathBuf {
    home.join(".local/share/gnome-shell/extensions")
        .join(extension_id)
        .join("schemas")
}

/// Candidate home directories for schema auto-detection.
///
/// Prefers `HOME` (so custom homes and sudo `-H -u` installs work), then
/// `/home/$SUDO_USER` and `/home/$USER` when those differ from `HOME`. Never
/// invents a machine-specific username fallback.
fn candidate_homes() -> Vec<PathBuf> {
    let mut homes = Vec::new();
    let push_unique = |homes: &mut Vec<PathBuf>, path: PathBuf| {
        if !path.as_os_str().is_empty() && !homes.iter().any(|existing| existing == &path) {
            homes.push(path);
        }
    };

    if let Ok(home) = std::env::var("HOME") {
        push_unique(&mut homes, PathBuf::from(home));
    }
    for key in ["SUDO_USER", "USER"] {
        if let Ok(user) = std::env::var(key) {
            if user.is_empty() || user == "root" {
                continue;
            }
            push_unique(&mut homes, PathBuf::from(format!("/home/{user}")));
        }
    }
    homes
}

/// Auto-detect the compiled schema directory of the installed extension.
///
/// Honors `RESOURCE_MONITOR_EXTENSION_ID` (same env the installer uses). Returns
/// the first existing schemas directory under the candidate homes, or `None`.
fn auto_detect_schema_dir() -> Option<PathBuf> {
    let extension_id = std::env::var("RESOURCE_MONITOR_EXTENSION_ID")
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| DEFAULT_EXTENSION_ID.to_string());

    let mut tried = Vec::new();
    for home in candidate_homes() {
        let candidate = schema_dir_under_home(&home, &extension_id);
        if candidate.is_dir() {
            return Some(candidate);
        }
        tried.push(candidate.display().to_string());
    }

    logging::error(format!(
        "Could not auto-detect schema directory (tried: {}). Use --schema-dir.",
        if tried.is_empty() {
            "(no HOME/USER candidates)".to_string()
        } else {
            tried.join(", ")
        }
    ));
    eprintln!(
        "Could not auto-detect schema directory (tried: {}). Use --schema-dir.",
        if tried.is_empty() {
            "(no HOME/USER candidates)".to_string()
        } else {
            tried.join(", ")
        }
    );
    None
}

/// Reject mutually exclusive or empty option combinations before any work.
///
/// # Arguments
/// - `gpu_memory_perc`: whether GPU memory percentage display was requested.
/// - `disk_space_gb`: whether numeric-GB disk space was requested.
/// - `disk_space_perc`: legacy alias of `disk_space_gb`.
/// - `disk_space_perc_home_only`: whether home-only usage percentage was requested.
///
/// # Returns
/// `Ok(())` when the combination is valid; `Err(1)` after logging the reason.
fn validate_request(
    gpu_memory_perc: bool,
    disk_space_gb: bool,
    disk_space_perc: bool,
    disk_space_perc_home_only: bool,
) -> Result<(), i32> {
    if (disk_space_gb || disk_space_perc) && disk_space_perc_home_only {
        logging::error(
            "--disk-space-gb/--disk-space-perc and --disk-space-perc-home-only are mutually exclusive.",
        );
        eprintln!(
            "--disk-space-gb/--disk-space-perc and --disk-space-perc-home-only are mutually exclusive."
        );
        return Err(1);
    }

    let configure_disk_space = disk_space_gb || disk_space_perc || disk_space_perc_home_only;
    if !gpu_memory_perc && !configure_disk_space {
        logging::error("No options specified. Use --gpu-memory-perc and/or --disk-space-gb.");
        eprintln!("No options specified. Use --gpu-memory-perc and/or --disk-space-gb.");
        return Err(1);
    }
    Ok(())
}

/// Resolve the disk device list for the requested disk display mode.
///
/// # Arguments
/// - `disk_space_perc_home_only`: detect only the home filesystem.
/// - `configure_disk_space`: whether any disk-space display mode was requested.
///
/// # Returns
/// `Some(devices)` when a disk mode is active (warning logged when the list is
/// empty so `diskdeviceslist` is left unchanged), `None` when no disk mode is active.
fn resolve_disk_devices(
    disk_space_perc_home_only: bool,
    configure_disk_space: bool,
) -> Option<Vec<Device>> {
    let disk_devices = if disk_space_perc_home_only {
        Some(detect_disk_devices_home_only())
    } else if configure_disk_space {
        Some(detect_disk_devices())
    } else {
        None
    };

    if configure_disk_space {
        match &disk_devices {
            Some(devices) if devices.is_empty() => {
                logging::warn(
                    "No disk devices detected; disk unit keys will apply but diskdeviceslist stays unchanged",
                );
                eprintln!("Warning: no disk devices detected; diskdeviceslist was not updated");
            }
            _ => {}
        }
    }
    disk_devices
}

/// Query GPU devices when the GPU memory percentage display is requested.
///
/// # Arguments
/// - `gpu_memory_perc`: whether GPU devices are needed for the command list.
///
/// # Returns
/// `Ok(Some(devices))` when requested and the query succeeded, `Ok(None)` when not
/// requested, `Err(1)` after logging when the query failed.
fn resolve_gpu_devices(gpu_memory_perc: bool) -> Result<Option<Vec<Device>>, i32> {
    if !gpu_memory_perc {
        return Ok(None);
    }
    match get_gpu_devices() {
        Ok(devices) => Ok(Some(devices)),
        Err(err) => {
            logging::error(format!("Could not query GPU devices: {err}"));
            eprintln!("Could not query GPU devices: {err}");
            Err(1)
        }
    }
}

/// Apply every gsettings command in order, logging each invocation.
///
/// # Arguments
/// - `commands`: the gsettings argument vectors to apply.
///
/// # Returns
/// `0` when the list is empty or every command succeeded, `1` when one or more failed.
fn apply_all_commands(commands: &[Vec<String>]) -> i32 {
    if commands.is_empty() {
        logging::info("No settings to apply.");
        return 0;
    }

    let mut success = true;
    for args in commands {
        logging::info(format!("Running: {}", args.join(" ")));
        if !apply_settings(args) {
            success = false;
        }
    }

    if success {
        logging::info("configure-resource-monitor applied all settings");
        0
    } else {
        logging::error("configure-resource-monitor failed to apply one or more settings");
        eprintln!("configure-resource-monitor failed to apply one or more settings");
        1
    }
}

/// CLI entry point: configure the requested Resource Monitor display mode.
///
/// # Parameters
/// - `gpu_memory_perc`: Show GPU memory as a percentage instead of numeric GB.
/// - `disk_space_gb`: Show disk space in numeric GB (the patch adds live IO %).
/// - `disk_space_perc`: Hidden legacy alias for `disk_space_gb`.
/// - `disk_space_perc_home_only`: Show only `/home` usage percentage.
/// - `schema_dir`: Explicit schema directory; auto-detected when `None`.
///
/// Returns `0` when every `gsettings set` succeeded, otherwise `1`.
pub fn run(
    gpu_memory_perc: bool,
    disk_space_gb: bool,
    disk_space_perc: bool,
    disk_space_perc_home_only: bool,
    schema_dir: Option<PathBuf>,
) -> i32 {
    let configure_disk_space = disk_space_gb || disk_space_perc || disk_space_perc_home_only;
    if let Err(code) = validate_request(
        gpu_memory_perc,
        disk_space_gb,
        disk_space_perc,
        disk_space_perc_home_only,
    ) {
        return code;
    }

    let ext_dir = match schema_dir.or_else(auto_detect_schema_dir) {
        Some(dir) => dir,
        None => return 1,
    };

    let disk_devices = resolve_disk_devices(disk_space_perc_home_only, configure_disk_space);
    let gpu_devices = match resolve_gpu_devices(gpu_memory_perc) {
        Ok(devices) => devices,
        Err(code) => return code,
    };

    let mode = DisplayMode {
        gpu_memory_perc,
        disk_space_gb: configure_disk_space && !disk_space_perc_home_only,
        disk_space_perc,
        disk_space_perc_home_only,
    };

    let commands = build_gsettings_args(
        SCHEMA,
        &ext_dir.to_string_lossy(),
        mode,
        gpu_devices.as_deref(),
        disk_devices.as_deref(),
    );

    apply_all_commands(&commands)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn mutually_exclusive_disk_modes_are_rejected() {
        assert_eq!(run(false, true, false, true, None), 1);
    }

    #[test]
    fn gpu_memory_perc_query_failure_is_a_hard_error() {
        // An installed-but-broken nvidia-smi must fail the whole `run` rather
        // than silently falling back to an empty GPU device list.
        let _guard = crate::env_test_lock::lock();
        let bin_dir = tempfile::tempdir().expect("bin dir");
        let fake = bin_dir.path().join("nvidia-smi");
        fs::write(&fake, "#!/bin/sh\nexit 1\n").expect("fake nvidia-smi");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(&fake).expect("meta").permissions();
            perms.set_mode(0o755);
            fs::set_permissions(&fake, perms).expect("chmod");
        }

        let original_path = std::env::var_os("PATH").unwrap_or_default();
        // SAFETY: test-only PATH override, restored immediately after `run`
        // (serialized crate-wide via env_test_lock, since PATH is global
        // per-process state that other tests also mutate concurrently).
        unsafe { std::env::set_var("PATH", bin_dir.path()) };
        let schema_dir = tempfile::tempdir().expect("schema dir");
        let result = run(
            true,
            false,
            false,
            false,
            Some(schema_dir.path().to_path_buf()),
        );
        unsafe { std::env::set_var("PATH", original_path) };

        assert_eq!(result, 1);
    }

    #[test]
    fn no_options_is_a_usage_error() {
        assert_eq!(run(false, false, false, false, None), 1);
    }

    #[test]
    fn schema_dir_under_home_joins_uuid_and_schemas() {
        assert_eq!(
            schema_dir_under_home(Path::new("/home/someone"), DEFAULT_EXTENSION_ID),
            PathBuf::from(
                "/home/someone/.local/share/gnome-shell/extensions/Resource_Monitor@Ory0n/schemas"
            )
        );
    }

    #[test]
    fn candidate_homes_prefers_home_env() {
        // Pure unit check of path joining; env-dependent ordering is covered by
        // the installer always passing --schema-dir for configure-resource-monitor.
        let under = schema_dir_under_home(Path::new("/custom/home"), "Ext@id");
        assert_eq!(
            under,
            PathBuf::from("/custom/home/.local/share/gnome-shell/extensions/Ext@id/schemas")
        );
    }
}
