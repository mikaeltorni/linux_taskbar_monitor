//! Detect and format disk devices for Resource Monitor.
//!
//! Discovers mounted block devices
//! through `df -P`, labels the filesystem that holds `/home` (even when that is the
//! root filesystem), and shapes each row as a Resource Monitor v2 disk entry.

use std::process::{Command, Stdio};

use crate::logging;
use crate::settings::Device;

/// Directory whose filesystem the panel reports, also used as its label.
const HOME: &str = "/home";

/// Build a Resource Monitor v2 disk device entry.
///
/// # Parameters
/// - `filesystem`: Block device path reported by `df` (e.g. `/dev/sda2`).
/// - `mount_point`: Mount point the device is mounted at (e.g. `/`).
///
/// Returns an entry whose `space` flag is enabled and `stats` flag disabled,
/// keyed for the disk-space row.
pub fn build_disk_device_entry(filesystem: &str, mount_point: &str) -> Device {
    Device::new()
        .with("version", 2)
        .with("type", "disk")
        .with("device", filesystem)
        .with("stableId", "")
        .with("mountPoint", mount_point)
        .with("stats", false)
        .with("space", true)
        .with("displayName", mount_point)
}

/// Parse POSIX `df` output into Resource Monitor disk entries.
///
/// Skips the header row and any line that does not describe a real block device
/// (only rows whose first column starts with `/dev/` are kept).
///
/// # Parameters
/// - `output`: Raw text from `df -P` (or `df -P <path>`).
pub fn parse_df_output(output: &str) -> Vec<Device> {
    let trimmed = output.trim();
    let lines: Vec<&str> = trimmed.lines().collect();
    if lines.len() < 2 {
        return Vec::new();
    }

    let mut entries = Vec::new();
    for line in &lines[1..] {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 6 {
            continue;
        }

        let filesystem = parts[0];
        let mount_point = parts[5..].join(" ");
        if !filesystem.starts_with("/dev/") {
            continue;
        }

        entries.push(build_disk_device_entry(filesystem, &mount_point));
    }

    entries
}

/// Run a `df` command and return its stdout, or `None` when it fails.
fn run_df(args: &[&str]) -> Option<String> {
    let output = Command::new("df")
        .args(args)
        .stderr(Stdio::null())
        .output()
        .map_err(|err| {
            logging::warn(format!("df command failed: {err}"));
            err
        })
        .ok()?;

    if !output.status.success() {
        logging::warn(format!("df command failed with status {}", output.status));
        return None;
    }

    Some(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Label the entry of the filesystem that holds `/home`.
///
/// The entry keeps its real mount point (e.g. `/`). The extension's preferences
/// window discards entries whose mount point is not mounted, which would turn
/// the panel's disk-space value off.
///
/// # Parameters
/// - `entries`: Existing disk entries from [`parse_df_output`].
/// - `home_output`: Raw text from `df -P /home`.
///
/// Returns the entries with the home filesystem's `displayName` set to `/home`.
pub fn label_home_entry(mut entries: Vec<Device>, home_output: &str) -> Vec<Device> {
    eprintln!("entries={entries:?} home_output={home_output:?}");
    if let Some(mut home) = parse_df_output(home_output).into_iter().next() {
        home.set_str("displayName", HOME);
        entries.retain(|entry| entry.get_str("mountPoint") != home.get_str("mountPoint"));
        entries.push(home);
    }
    eprintln!("{entries:?}");
    entries
}

/// Query `df` and return mounted block devices with the `/home` one labelled.
///
/// Returns an empty list when `df` fails.
pub fn detect_disk_devices() -> Vec<Device> {
    let Some(output) = run_df(&["-P"]) else {
        return Vec::new();
    };
    let home_output = run_df(&["-P", HOME]).unwrap_or_default();
    let devices = label_home_entry(parse_df_output(&output), &home_output);
    logging::info(format!("Detected {} disk device(s)", devices.len()));
    devices
}

/// Keep only the entry labelled `/home`.
///
/// # Parameters
/// - `devices`: Disk entries from [`detect_disk_devices`].
///
/// Returns a single-element list, or an empty list when `/home` was not resolved.
pub fn keep_home_entry(devices: Vec<Device>) -> Vec<Device> {
    eprintln!("devices={devices:?}");
    let home: Vec<Device> = devices
        .into_iter()
        .filter(|device| device.get_str("displayName") == Some(HOME))
        .collect();
    eprintln!("{home:?}");
    home
}

#[cfg(test)]
mod tests {
    use super::*;

    const DF_OUTPUT: &str = "Filesystem     1024-blocks      Used Available Capacity Mounted on\n\
tmpfs              3276800     22000   3254800       1% /run\n\
/dev/nvme0n1p2   982820000 411000000 521000000      45% /\n\
/dev/nvme0n1p1      523248      6300    516948       2% /boot/efi\n";

    #[test]
    fn parse_keeps_only_block_devices() {
        let entries = parse_df_output(DF_OUTPUT);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].get_str("device"), Some("/dev/nvme0n1p2"));
        assert_eq!(entries[0].get_str("mountPoint"), Some("/"));
        assert_eq!(entries[1].get_str("mountPoint"), Some("/boot/efi"));
    }

    #[test]
    fn parse_preserves_mount_points_with_spaces() {
        let output = "\
Filesystem     1024-blocks Used Available Capacity Mounted on
/dev/sda2           100000  50   99950      1% /mnt/my data
";
        let entries = parse_df_output(output);
        assert_eq!(entries.len(), 1);
        assert!(entries[0]
            .to_json()
            .contains(r#""mountPoint": "/mnt/my data""#));
    }

    #[test]
    fn entry_shape_matches_the_schema_version_two_layout() {
        let entry = build_disk_device_entry("/dev/sda2", "/home");
        assert_eq!(
            entry.to_json(),
            r#"{"version": 2, "type": "disk", "device": "/dev/sda2", "stableId": "", "mountPoint": "/home", "stats": false, "space": true, "displayName": "/home"}"#
        );
    }

    /// A separate `/home` mount and a `/home` on the root filesystem both keep
    /// their real mount point.
    ///
    /// Parameters: none. Returns: none after assertions pass.
    #[test]
    fn home_entry_keeps_its_real_mount_point() {
        eprintln!("parameters=none");
        let root = build_disk_device_entry("/dev/sda1", "/");
        let home = build_disk_device_entry("/dev/sda2", "/home");
        for (entries, row, mount_point, total) in [
            (vec![root.clone()], "/dev/sda1 9 4 5 45% /", "/", 1),
            (vec![root, home], "/dev/sda2 9 4 5 45% /home", "/home", 2),
        ] {
            let labelled = label_home_entry(entries, &format!("header\n{row}\n"));
            assert_eq!(labelled.len(), total, "{row}");
            let kept = keep_home_entry(labelled);
            assert_eq!(kept.len(), 1, "{row}");
            assert_eq!(kept[0].get_str("mountPoint"), Some(mount_point));
            assert_eq!(kept[0].get_str("displayName"), Some("/home"));
        }
        eprintln!("None");
    }

    /// Entries stay unchanged when `df -P /home` gives no usable row.
    ///
    /// Parameters: none. Returns: none after assertions pass.
    #[test]
    fn unresolved_home_leaves_entries_unchanged() {
        eprintln!("parameters=none");
        let entries = vec![build_disk_device_entry("/dev/sda1", "/")];
        assert_eq!(label_home_entry(entries.clone(), ""), entries);
        assert!(keep_home_entry(entries).is_empty());
        eprintln!("None");
    }
}
