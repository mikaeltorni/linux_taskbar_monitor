//! Download, verify, patch and publish the Resource Monitor extension.
//!
//! All work happens in a private staging directory. The installed extension is
//! replaced only after every core patch succeeded, and is restored when the
//! final rename fails.
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::logging;
use crate::panel_settings::{apply_core, Spacing};
use crate::patch_refresh::sync_user_schemas;
use crate::{patch_cpu_heat, patch_metadata, patch_refresh, patch_timer_recovery};

/// Version high enough that GNOME never updates over the local patches.
const PINNED_VERSION: &str = "9999";

/// What to install and how to configure it.
#[derive(Debug, clap::Args)]
pub struct CoreInstall {
    /// Address of the extension archive.
    #[arg(long)]
    url: String,
    /// Expected SHA-256 of the archive; an empty value is refused.
    #[arg(long)]
    sha256: String,
    /// Degrees Celsius below the limit at which the CPU temperature appears.
    #[arg(long, default_value = patch_cpu_heat::DEFAULT_MARGIN, allow_hyphen_values = true, value_parser = patch_cpu_heat::parse_margin)]
    margin: u16,
    /// Whether values keep a reserved width.
    #[arg(long, value_enum, default_value_t = Spacing::Stable)]
    spacing: Spacing,
    /// Extension directory to create or replace.
    extension_dir: PathBuf,
}

/// Run a tool with inherited output and require success.
/// Parameters: program - tool name; arguments - its arguments.
/// Returns: nothing, or a message naming the tool that failed.
fn run_tool<S: AsRef<OsStr>>(program: &str, arguments: &[S]) -> Result<(), String> {
    logging::debug(format!("run_tool program={program}"));
    let status = Command::new(program)
        .args(arguments)
        .status()
        .map_err(|err| format!("could not run {program}: {err}"))?;
    if status.success() {
        return Ok(());
    }
    Err(format!("{program} failed with {status}"))
}

/// Read a tool's standard output and require success.
/// Parameters: program - tool name; argument - its only argument.
/// Returns: the output, or a message naming the tool that failed.
fn read_tool(program: &str, argument: &OsStr) -> Result<String, String> {
    logging::debug(format!("read_tool program={program}"));
    let output = Command::new(program)
        .arg(argument)
        .output()
        .map_err(|err| format!("could not run {program}: {err}"))?;
    if !output.status.success() {
        return Err(format!("{program} failed with {}", output.status));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Read the major version from `gnome-shell --version`.
/// Parameters: text - for example `GNOME Shell 46.0`.
/// Returns: the major version, or none when it is absent or zero.
fn major_version(text: &str) -> Option<u32> {
    logging::debug(format!("major_version text={}", text.trim()));
    let version = text.split_whitespace().nth(2)?;
    version
        .split('.')
        .next()?
        .parse()
        .ok()
        .filter(|major| *major > 0)
}

/// Download the archive and compare its checksum.
/// Parameters: url - archive address; expected - SHA-256 text; archive - file to create.
/// Returns: nothing, or why the archive was refused.
fn download(url: &str, expected: &str, archive: &Path) -> Result<(), String> {
    logging::info(format!("download url={url}"));
    if expected.is_empty() {
        return Err("TBM_EXTENSION_SHA256 is unset or empty; refusing to install an unverified Resource Monitor zip".to_string());
    }
    run_tool(
        "curl",
        &[
            OsStr::new("-fL"),
            OsStr::new(url),
            OsStr::new("-o"),
            archive.as_os_str(),
        ],
    )?;
    let digest = read_tool("sha256sum", archive.as_os_str())?;
    if digest.split_whitespace().next() == Some(expected.to_ascii_lowercase().as_str()) {
        return Ok(());
    }
    Err(format!(
        "Resource Monitor zip SHA-256 mismatch (expected {expected})"
    ))
}

/// Apply every core patch to the staged extension.
/// Parameters: staging - extracted extension; shell - running major version; margin - CPU margin.
/// Returns: nothing, or the name of the patch that failed.
fn patch_staged(staging: &Path, shell: u32, margin: u16) -> Result<(), String> {
    logging::debug(format!("patch_staged shell={shell} margin={margin}"));
    let metadata = staging.join("metadata.json");
    let patches: [(&str, &dyn Fn() -> i32); 4] = [
        ("refresh interval", &|| patch_refresh::run(staging)),
        ("CPU temperature", &|| patch_cpu_heat::run(staging, margin)),
        ("timer recovery", &|| patch_timer_recovery::run(staging)),
        ("metadata", &|| {
            patch_metadata::run(&metadata, &shell.to_string(), Some(PINNED_VERSION))
        }),
    ];
    for (name, patch) in patches {
        if patch() != 0 {
            return Err(format!("{name} patch failed; nothing was installed"));
        }
    }
    Ok(())
}

/// Add a suffix to a directory name.
/// Parameters: path - directory; suffix - text to append.
/// Returns: the sibling path.
fn sibling(path: &Path, suffix: &str) -> PathBuf {
    logging::debug(format!("sibling suffix={suffix}"));
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

/// Remove a directory tree that may be absent.
/// Parameters: path - directory to remove.
/// Returns: nothing, or the removal error.
fn remove_tree(path: &Path) -> Result<(), String> {
    logging::debug(format!("remove_tree path={}", path.display()));
    match fs::remove_dir_all(path) {
        Err(err) if err.kind() != std::io::ErrorKind::NotFound => {
            Err(format!("could not remove {}: {err}", path.display()))
        }
        _ => Ok(()),
    }
}

/// Replace the installed extension with the staged one.
///
/// The old tree is moved aside, never deleted, until the new one is in place.
/// Parameters: staging - patched extension; target - directory to replace.
/// Returns: nothing, or why the old extension was kept.
fn publish(staging: &Path, target: &Path) -> Result<(), String> {
    logging::info(format!("publish target={}", target.display()));
    let fresh = sibling(target, ".new");
    let backup = sibling(target, ".old");
    if !target.exists() && backup.exists() {
        // A previous run stopped between the two renames.
        fs::rename(&backup, target).map_err(|err| format!("could not restore backup: {err}"))?;
    }
    remove_tree(&fresh)?;
    remove_tree(&backup)?;
    fs::create_dir_all(&fresh)
        .map_err(|err| format!("could not create {}: {err}", fresh.display()))?;
    let copied = run_tool(
        "cp",
        &[
            OsStr::new("-a"),
            staging.join(".").as_os_str(),
            fresh.as_os_str(),
        ],
    );
    if let Err(err) = copied {
        remove_tree(&fresh)?;
        return Err(err);
    }
    let replaced = target.exists();
    if replaced {
        if let Err(err) = fs::rename(target, &backup) {
            remove_tree(&fresh)?;
            return Err(format!("could not move live extension aside: {err}"));
        }
    }
    if let Err(err) = fs::rename(&fresh, target) {
        if replaced {
            fs::rename(&backup, target).map_err(|rollback| {
                format!(
                    "rollback failed ({rollback}); backup at {}",
                    backup.display()
                )
            })?;
        }
        return Err(format!("could not publish Resource Monitor: {err}"));
    }
    remove_tree(&backup)
}

/// Install and configure the extension.
/// Parameters: request - archive, target and configuration.
/// Returns: nothing, or the first failure.
fn install(request: &CoreInstall) -> Result<(), String> {
    logging::debug(format!("install {request:?}"));
    // Read the version first so a failure costs no download.
    let version = read_tool("gnome-shell", OsStr::new("--version"))?;
    let shell = major_version(&version).ok_or(
        "could not parse GNOME Shell version from 'gnome-shell --version' (needed to pin metadata against EGO overwrite)",
    )?;
    let workspace = tempfile::tempdir()
        .map_err(|err| format!("could not create a staging directory: {err}"))?;
    let archive = workspace.path().join("resource-monitor.zip");
    let staging = workspace.path().join("staging");
    download(&request.url, &request.sha256, &archive)?;
    run_tool(
        "unzip",
        &[
            OsStr::new("-q"),
            archive.as_os_str(),
            OsStr::new("-d"),
            staging.as_os_str(),
        ],
    )?;
    patch_staged(&staging, shell, request.margin)?;
    publish(&staging, &request.extension_dir)?;
    sync_user_schemas(&request.extension_dir.join("schemas"))?;
    if !apply_core(&request.extension_dir, request.spacing) {
        eprintln!("WARN: some Resource Monitor settings were not applied.");
    }
    Ok(())
}

/// CLI entry point: install the core extension.
/// Parameters: request - archive, target and configuration.
/// Returns: process exit code, 0 when installed and 1 after reporting a failure.
pub fn run(request: &CoreInstall) -> i32 {
    logging::info("install-core starting");
    match install(request) {
        Ok(()) => 0,
        Err(err) => {
            logging::error(&err);
            eprintln!("ERROR: {err}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Accept real version lines and refuse unusable ones.
    /// Parameters: none.
    /// Returns: none after assertions pass.
    #[test]
    fn major_version_needs_a_positive_number() {
        for (text, expected) in [
            ("GNOME Shell 46.0\n", Some(46)),
            ("GNOME Shell 50.beta", Some(50)),
            ("GNOME Shell 0", None),
            ("GNOME Shell", None),
            ("", None),
        ] {
            assert_eq!(major_version(text), expected, "{text}");
        }
    }

    /// Refuse a missing checksum before anything is downloaded.
    /// Parameters: none.
    /// Returns: none after assertions pass.
    #[test]
    fn empty_checksum_is_refused() {
        let err = download("https://example.invalid", "", Path::new("/nonexistent")).unwrap_err();
        assert!(err.contains("refusing to install"), "{err}");
    }

    /// Replace the old tree, and recover one left behind by an interrupted run.
    /// Parameters: none.
    /// Returns: none after assertions pass.
    #[test]
    fn publish_replaces_or_keeps_the_extension() {
        // Other tests replace PATH, which publishing needs to find `cp`.
        let _guard = crate::env_test_lock::lock();
        let dir = tempfile::tempdir().unwrap();
        let staging = dir.path().join("staging");
        let target = dir.path().join("extension");
        fs::create_dir(&staging).unwrap();
        fs::write(staging.join("new"), "").unwrap();
        fs::create_dir(dir.path().join("extension.old")).unwrap();
        fs::write(dir.path().join("extension.old/old"), "").unwrap();
        assert!(publish(&dir.path().join("absent"), &target).is_err());
        assert!(target.join("old").exists());
        publish(&staging, &target).unwrap();
        assert!(target.join("new").exists() && !target.join("old").exists());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
    }
}
