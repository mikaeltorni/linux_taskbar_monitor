//! `rm-monitor` — standalone helpers for the Linux Taskbar Monitor Resource
//! Monitor installer (tested on Ubuntu 24.04 / GNOME Shell 46).
//!
//! One binary replaces the Python and Node helper scripts the installer used to
//! shell out to, so a clean install needs no `python3` or `node` runtime. Each
//! subcommand keeps the exit codes and stdout contract of the script it
//! replaces: machine-readable installer payloads (`report-cuda-devices`,
//! `gsettings-strv`) stay on stdout alone; patchers also print a short human
//! progress line on stdout for interactive runs. Structured diagnostics go to
//! the repository `.log/` sink (and errors also to stderr).

mod configure;
mod disks;
#[cfg(test)]
mod env_test_lock;
mod gradient_colors;
mod gsettings_strv;
mod install_core;
mod logging;
mod panel_settings;
mod patch_colors;
mod patch_cpu_heat;
mod patch_disk;
mod patch_eth_icon;
mod patch_file;
mod patch_flash;
mod patch_metadata;
mod patch_process_popup;
mod patch_refresh;
mod patch_stable_width;
mod patch_text;
mod patch_timer_recovery;
mod patch_vram;
mod report_cuda;
mod settings;
mod window_rules;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

/// Resource Monitor GSettings schema.
const SCHEMA: &str = "org.gnome.shell.extensions.resource-monitor";

#[derive(Parser)]
#[command(
    name = "rm-monitor",
    about = "Helpers for installing and patching the Resource Monitor GNOME Shell extension",
    version
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Append or remove a value in a GSettings string array read from `CURRENT`.
    GsettingsStrv {
        /// Either `append` or `remove`.
        action: String,
        /// Value to add or drop.
        value: String,
    },

    /// Print the GSettings GPU device array reported by `nvidia-smi`.
    ReportCudaDevices,

    /// Configure Resource Monitor extension display settings.
    ConfigureResourceMonitor {
        /// Set GPU memory to percentage mode (used/total %).
        #[arg(long)]
        gpu_memory_perc: bool,
        /// Free `/home` space in GB (installer default); live IO % comes from patch-disk.
        #[arg(long)]
        disk_space_gb: bool,
        /// Legacy alias for `--disk-space-gb`, kept for installer compatibility.
        #[arg(long, hide = true)]
        disk_space_perc: bool,
        /// Show /home disk space as percentage of total.
        #[arg(long)]
        disk_space_perc_home_only: bool,
        /// Path to the extension schemas directory (auto-detected if omitted).
        #[arg(long, value_name = "PATH")]
        schema_dir: Option<PathBuf>,
    },

    /// Add a shell version to metadata.json and pin the extension version.
    PatchExtensionMetadata {
        /// Path to the extension's metadata.json.
        metadata: PathBuf,
        /// Shell version string to add (e.g. `46`).
        shell_version: String,
        /// Optional version-pin integer that outranks extensions.gnome.org.
        pin: Option<String>,
    },

    /// Enable 0.1-60 second refresh intervals in an installed extension.
    PatchRefresh {
        /// Installed Resource Monitor extension directory.
        extension_dir: PathBuf,
    },

    /// Remove the brackets around the GPU VRAM value.
    PatchVram {
        /// Path to the extension's panel/containers.js.
        containers: PathBuf,
    },

    /// Replace `_getUsageColor` with 256-step RGB gradients.
    PatchColors {
        /// Path to the extension's extension.js.
        extension: PathBuf,
    },

    /// Show free disk space plus live IO activity percentage.
    PatchDisk {
        /// Path to the extension's panel/containers.js.
        containers: PathBuf,
    },

    /// Drop the ethernet display icon, keeping its value and unit.
    PatchEthIcon {
        /// Path to the extension's panel/mainGui.js.
        main_gui: PathBuf,
    },

    /// Make left-click open a popup listing the top process users of each metric.
    PatchProcessPopup {
        /// Trailing window, in minutes, the popup ranks processes over.
        /// Overridden live by the `TBM` environment variable.
        #[arg(long, value_name = "MINUTES", default_value_t = patch_process_popup::DEFAULT_WINDOW_MINUTES)]
        window_minutes: u32,
        /// Path to the extension's extension.js.
        extension: PathBuf,
    },

    /// Reserve (or release) fixed widths for the activity and VRAM labels.
    PatchStableWidth {
        /// `stable` reserves the widths; `compact` releases them.
        #[arg(long, default_value = "stable")]
        mode: String,
        /// Path to the extension's panel/containers.js.
        containers: PathBuf,
    },

    /// Flash the RAM/disk panel indicators slowly when the resource runs low.
    PatchFlash {
        /// Flash the RAM indicator when free RAM drops below this percent.
        #[arg(long, default_value_t = patch_flash::DEFAULT_RAM_FREE_PERCENT)]
        ram_free_percent: u32,
        /// Flash the disk-space indicator when free space drops below this percent.
        #[arg(long, default_value_t = patch_flash::DEFAULT_DISK_FREE_PERCENT)]
        disk_free_percent: u32,
        /// Blink half-period in milliseconds (slow flash).
        #[arg(long, default_value_t = patch_flash::DEFAULT_FLASH_INTERVAL_MS)]
        interval_ms: u32,
        /// Opacity (0-255) of a flashing indicator during its dim phase.
        #[arg(long, default_value_t = patch_flash::DEFAULT_DIM_OPACITY)]
        dim_opacity: u32,
        /// Installed Resource Monitor extension directory.
        extension_dir: PathBuf,
    },
    /// Show the CPU temperature when it nears the processor's limit.
    PatchCpuHeat {
        /// Degrees Celsius below the limit at which it appears (0-999).
        #[arg(long, default_value = patch_cpu_heat::DEFAULT_MARGIN, allow_hyphen_values = true, value_parser = patch_cpu_heat::parse_margin)]
        margin: u16,
        /// Extracted Resource Monitor extension directory.
        extension_dir: PathBuf,
    },
    /// Write the Wayland window-rules extension with an empty rule list.
    InstallWindowRules {
        /// Extension directory to create or refresh.
        extension_dir: PathBuf,
    },
    /// Restart panel timers that stop while the extension stays loaded.
    PatchTimerRecovery {
        /// Extracted or installed Resource Monitor extension directory.
        extension_dir: PathBuf,
    },
    /// Download, verify, patch, publish and configure the extension.
    InstallCore(install_core::CoreInstall),
    /// Reserve or release the width of the panel values.
    ApplyPanelWidths {
        /// Whether values keep a reserved width.
        #[arg(long, value_enum)]
        mode: panel_settings::Spacing,
        /// Installed Resource Monitor extension directory.
        extension_dir: PathBuf,
    },
    /// Set how often the panel refreshes.
    ApplyRefreshInterval {
        /// Interval in milliseconds.
        #[arg(long, value_parser = clap::value_parser!(u32).range(100..=2000))]
        milliseconds: u32,
        /// Installed Resource Monitor extension directory.
        extension_dir: PathBuf,
    },
}

fn main() -> ExitCode {
    logging::init();

    let cli = Cli::parse();
    let code = match cli.command {
        Command::GsettingsStrv { action, value } => match gsettings_strv::run(&action, &value) {
            Ok(()) => 0,
            Err(code) => code,
        },
        Command::ReportCudaDevices => report_cuda::run(),
        Command::ConfigureResourceMonitor {
            gpu_memory_perc,
            disk_space_gb,
            disk_space_perc,
            disk_space_perc_home_only,
            schema_dir,
        } => configure::run(
            gpu_memory_perc,
            disk_space_gb,
            disk_space_perc,
            disk_space_perc_home_only,
            schema_dir,
        ),
        Command::PatchExtensionMetadata {
            metadata,
            shell_version,
            pin,
        } => patch_metadata::run(&metadata, &shell_version, pin.as_deref()),
        Command::PatchRefresh { extension_dir } => patch_refresh::run(&extension_dir),
        Command::PatchVram { containers } => patch_vram::run(&containers),
        Command::PatchColors { extension } => patch_colors::run(&extension),
        Command::PatchDisk { containers } => patch_disk::run(&containers),
        Command::PatchEthIcon { main_gui } => patch_eth_icon::run(&main_gui),
        Command::PatchProcessPopup {
            window_minutes,
            extension,
        } => patch_process_popup::run(&extension, window_minutes),
        Command::PatchStableWidth { mode, containers } => {
            patch_stable_width::run(&mode, &containers)
        }
        Command::PatchCpuHeat {
            margin,
            extension_dir,
        } => patch_cpu_heat::run(&extension_dir, margin),
        Command::InstallWindowRules { extension_dir } => window_rules::run(&extension_dir),
        Command::PatchTimerRecovery { extension_dir } => patch_timer_recovery::run(&extension_dir),
        Command::InstallCore(request) => install_core::run(&request),
        Command::ApplyPanelWidths {
            mode,
            extension_dir,
        } => i32::from(!panel_settings::apply_widths(&extension_dir, mode)),
        Command::ApplyRefreshInterval {
            milliseconds,
            extension_dir,
        } => panel_settings::run_refresh_interval(&extension_dir, milliseconds),
        Command::PatchFlash {
            ram_free_percent,
            disk_free_percent,
            interval_ms,
            dim_opacity,
            extension_dir,
        } => patch_flash::run(
            &extension_dir,
            ram_free_percent,
            disk_free_percent,
            interval_ms,
            dim_opacity,
        ),
    };

    ExitCode::from(u8::try_from(code).unwrap_or(1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }

    #[test]
    fn every_documented_subcommand_parses() {
        let invocations: Vec<Vec<&str>> = vec![
            vec!["rm-monitor", "gsettings-strv", "append", "value"],
            vec!["rm-monitor", "gsettings-strv", "remove", "value"],
            vec!["rm-monitor", "report-cuda-devices"],
            vec![
                "rm-monitor",
                "install-core",
                "--url",
                "u",
                "--sha256",
                "s",
                "/ext",
            ],
            vec![
                "rm-monitor",
                "apply-panel-widths",
                "--mode",
                "compact",
                "/ext",
            ],
            vec![
                "rm-monitor",
                "apply-refresh-interval",
                "--milliseconds",
                "500",
                "/ext",
            ],
            vec!["rm-monitor", "patch-cpu-heat", "--margin", "30", "/ext"],
            vec!["rm-monitor", "install-window-rules", "ext"],
            vec!["rm-monitor", "patch-timer-recovery", "/ext"],
            vec![
                "rm-monitor",
                "configure-resource-monitor",
                "--gpu-memory-perc",
            ],
            vec![
                "rm-monitor",
                "configure-resource-monitor",
                "--disk-space-gb",
            ],
            vec![
                "rm-monitor",
                "configure-resource-monitor",
                "--disk-space-perc-home-only",
                "--schema-dir",
                "/tmp/schemas",
            ],
            vec![
                "rm-monitor",
                "patch-extension-metadata",
                "metadata.json",
                "46",
            ],
            vec![
                "rm-monitor",
                "patch-extension-metadata",
                "metadata.json",
                "46",
                "9999",
            ],
            vec!["rm-monitor", "patch-refresh", "/ext"],
            vec!["rm-monitor", "patch-vram", "containers.js"],
            vec!["rm-monitor", "patch-colors", "extension.js"],
            vec!["rm-monitor", "patch-disk", "containers.js"],
            vec!["rm-monitor", "patch-eth-icon", "mainGui.js"],
            vec!["rm-monitor", "patch-process-popup", "extension.js"],
            vec![
                "rm-monitor",
                "patch-process-popup",
                "--window-minutes",
                "120",
                "extension.js",
            ],
            vec!["rm-monitor", "patch-stable-width", "containers.js"],
            vec![
                "rm-monitor",
                "patch-stable-width",
                "--mode",
                "compact",
                "containers.js",
            ],
            vec!["rm-monitor", "patch-flash", "/ext"],
            vec![
                "rm-monitor",
                "patch-flash",
                "--ram-free-percent",
                "20",
                "--disk-free-percent",
                "10",
                "--interval-ms",
                "1500",
                "--dim-opacity",
                "160",
                "/ext",
            ],
        ];

        for invocation in invocations {
            Cli::try_parse_from(&invocation)
                .unwrap_or_else(|err| panic!("failed to parse {invocation:?}: {err}"));
        }
    }

    #[test]
    fn stable_width_defaults_to_stable_mode() {
        let cli = Cli::try_parse_from(["rm-monitor", "patch-stable-width", "containers.js"])
            .expect("parse");
        match cli.command {
            Command::PatchStableWidth { mode, .. } => assert_eq!(mode, "stable"),
            _ => panic!("unexpected subcommand"),
        }
    }

    #[test]
    fn process_popup_window_defaults_to_ten_minutes() {
        let cli = Cli::try_parse_from(["rm-monitor", "patch-process-popup", "extension.js"])
            .expect("parse");
        match cli.command {
            Command::PatchProcessPopup { window_minutes, .. } => {
                assert_eq!(window_minutes, 10);
                assert_eq!(window_minutes, patch_process_popup::DEFAULT_WINDOW_MINUTES);
            }
            _ => panic!("unexpected subcommand"),
        }
    }

    #[test]
    fn flash_thresholds_default_to_15_5_percent_1000_ms_and_dim_128() {
        let cli = Cli::try_parse_from(["rm-monitor", "patch-flash", "/ext"]).expect("parse");
        match cli.command {
            Command::PatchFlash {
                ram_free_percent,
                disk_free_percent,
                interval_ms,
                dim_opacity,
                ..
            } => {
                assert_eq!(ram_free_percent, patch_flash::DEFAULT_RAM_FREE_PERCENT);
                assert_eq!(disk_free_percent, patch_flash::DEFAULT_DISK_FREE_PERCENT);
                assert_eq!(interval_ms, patch_flash::DEFAULT_FLASH_INTERVAL_MS);
                assert_eq!(dim_opacity, patch_flash::DEFAULT_DIM_OPACITY);
                assert_eq!(ram_free_percent, 15);
                assert_eq!(disk_free_percent, 5);
                assert_eq!(interval_ms, 1000);
                assert_eq!(dim_opacity, 128);
            }
            _ => panic!("unexpected subcommand"),
        }
    }

    #[test]
    fn legacy_disk_space_perc_flag_is_still_accepted() {
        let cli = Cli::try_parse_from([
            "rm-monitor",
            "configure-resource-monitor",
            "--disk-space-perc",
        ])
        .expect("parse");
        match cli.command {
            Command::ConfigureResourceMonitor {
                disk_space_perc, ..
            } => assert!(disk_space_perc),
            _ => panic!("unexpected subcommand"),
        }
    }
}
