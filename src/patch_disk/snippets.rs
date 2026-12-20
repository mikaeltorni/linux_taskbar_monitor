//! JavaScript snippet constants for the disk-space patch (containers.js,
//! refreshers.js, extension.js upstream/patched forms and markers).

// ── containers.js snippets ───────────────────────────────────────────────────

pub(crate) const ORIGINAL_DISK_CONTAINER: &str = r#"export const DiskContainerSpace = GObject.registerClass(
  class DiskContainerSpace extends DiskContainer {
    add_element(filesystem, label) {
      this._elementsPath.push(filesystem);

      this._elementsName[filesystem] = _createNameLabel(label);

      this._elementsValue[filesystem] = _createValueLabel("--");

      this._elementsUnit[filesystem] = _createUnitLabel("GB");

      this.add_child(this._elementsName[filesystem]);
      this.add_child(this._elementsValue[filesystem]);
      this.add_child(this._elementsUnit[filesystem]);
    }

    update_element_value(filesystem, value, unit, style = "") {
      if (this._elementsValue[filesystem]) {
        this._elementsValue[filesystem].text = value;
        this._elementsValue[filesystem].style = style;
        this._elementsUnit[filesystem].text = unit;
      }
    }
  }
);"#;

pub(crate) const BROKEN_PATCHED_DISK_CONTAINER: &str = r#"export const DiskContainerSpace = GObject.registerClass(
  class DiskContainerSpace extends DiskContainer {
    add_element(filesystem, label) {
      this._elementsPath.push(filesystem);

      this._elementsName[filesystem] = _createNameLabel(label);

      this._elementsValue[filesystem] = _createValueLabel("--");

      this._elementsUnit[filesystem] = _createUnitLabel("KB");

      // Secondary value label for free space in GB
      this._elementsSecondaryValue[filesystem] = _createValueLabel("", [
        "resource-monitor-secondary-value",
      ]);

      this._elementsSecondaryUnit[filesystem] = _createUnitLabel("GB", [
        "resource-monitor-secondary-unit",
      ]);

      // Space separator between primary and secondary values
      const spaceSep = new St.Label({ text: "  " });

      this.add_child(this._elementsName[filesystem]);
      this.add_child(this._elementsValue[filesystem]);
      this.add_child(this._elementsUnit[filesystem]);
      this.add_child(spaceSep);
      this.add_child(this._elementsSecondaryValue[filesystem]);
      this.add_child(this._elementsSecondaryUnit[filesystem]);
    }

    update_element_value(filesystem, value, unit, style = "") {
      if (this._elementsValue[filesystem]) {
        this._elementsValue[filesystem].text = value;
        this._elementsValue[filesystem].style = style;
        this._elementsUnit[filesystem].text = unit;
      }
    }

    update_element_secondary_value(filesystem, value, unit, style = "") {
      if (this._elementsSecondaryValue[filesystem]) {
        this._elementsSecondaryValue[filesystem].text = value;
        this._elementsSecondaryValue[filesystem].style = style;
        this._elementsSecondaryUnit[filesystem].text = unit;
        this._elementsSecondaryUnit[filesystem].style = style;
      }
    }
  }
);"#;

pub(crate) const FIXED_DISK_CONTAINER: &str = r#"export const DiskContainerSpace = GObject.registerClass(
  class DiskContainerSpace extends DiskContainer {
    _init() {
      super._init();

      this._elementsSecondaryValue = [];
      this._elementsSecondaryUnit = [];
    }

    add_element(filesystem, label) {
      this._elementsPath.push(filesystem);

      this._elementsName[filesystem] = _createNameLabel(label);

      this._elementsValue[filesystem] = _createValueLabel("--");

      this._elementsUnit[filesystem] = _createUnitLabel("KB");

      this._elementsSecondaryValue[filesystem] = _createValueLabel("", [
        "resource-monitor-secondary-value",
      ]);

      this._elementsSecondaryUnit[filesystem] = _createUnitLabel("%", [
        "resource-monitor-secondary-unit",
      ]);

      const spaceSep = new St.Label({ text: "  " });

      this.add_child(this._elementsName[filesystem]);
      this.add_child(this._elementsValue[filesystem]);
      this.add_child(this._elementsUnit[filesystem]);
      this.add_child(spaceSep);
      this.add_child(this._elementsSecondaryValue[filesystem]);
      this.add_child(this._elementsSecondaryUnit[filesystem]);
    }

    cleanup_elements() {
      super.cleanup_elements();

      this._elementsSecondaryValue = [];
      this._elementsSecondaryUnit = [];
    }

    update_element_value(filesystem, value, unit, style = "") {
      if (this._elementsValue[filesystem]) {
        this._elementsValue[filesystem].text = value;
        this._elementsValue[filesystem].style = style;
        this._elementsUnit[filesystem].text = unit;
        this._elementsUnit[filesystem].style = style;
      }
    }

    update_element_secondary_value(filesystem, value, unit, style = "") {
      if (this._elementsSecondaryValue[filesystem]) {
        this._elementsSecondaryValue[filesystem].text = value;
        this._elementsSecondaryValue[filesystem].style = style;
        this._elementsSecondaryUnit[filesystem].text = unit;
        this._elementsSecondaryUnit[filesystem].style = style;
      }
    }
  }
);"#;

/// Marker proving `containers.js` already carries the current disk patch
/// (secondary unit is `%`, not the older broken `"GB"` form).
pub(crate) const DISK_CONTAINER_MARKER: &str =
    "this._elementsSecondaryUnit[filesystem] = _createUnitLabel(\"%\", [";

/// Required by both container migrations: the patched `_init` field list.
pub(crate) const SECONDARY_INIT_MARKER: &str = "this._elementsSecondaryValue = [];";

pub(crate) const STYLE_DISK_UNIT_FROM: &str = r#"        this._elementsValue[filesystem].text = value;
        this._elementsValue[filesystem].style = style;
        this._elementsUnit[filesystem].text = unit;"#;

pub(crate) const STYLE_DISK_UNIT_TO: &str = r#"        this._elementsValue[filesystem].text = value;
        this._elementsValue[filesystem].style = style;
        this._elementsUnit[filesystem].text = unit;
        this._elementsUnit[filesystem].style = style;"#;

pub(crate) const STYLE_DISK_SECONDARY_FROM: &str = r#"    update_element_secondary_value(filesystem, value, unit) {
      if (this._elementsSecondaryValue[filesystem]) {
        this._elementsSecondaryValue[filesystem].text = value;
        this._elementsSecondaryUnit[filesystem].text = unit;
      }
    }"#;

pub(crate) const STYLE_DISK_SECONDARY_TO: &str = r#"    update_element_secondary_value(filesystem, value, unit, style = "") {
      if (this._elementsSecondaryValue[filesystem]) {
        this._elementsSecondaryValue[filesystem].text = value;
        this._elementsSecondaryValue[filesystem].style = style;
        this._elementsSecondaryUnit[filesystem].text = unit;
        this._elementsSecondaryUnit[filesystem].style = style;
      }
    }"#;

pub(crate) const UNIT_TEXT_LINE: &str = "        this._elementsUnit[filesystem].text = unit;\n";
pub(crate) const UNIT_STYLE_LINE: &str = "        this._elementsUnit[filesystem].style = style;\n";

// ── refreshers.js snippets ───────────────────────────────────────────────────

pub(crate) const ORIGINAL_REFRESH_UPDATE: &str = r#"          indicator._diskSpaceBox.update_element_value(
            entry.filesystem,
            `${indicator._getValueFixed(display.value, "diskSpace")}`,
            display.unit,
            indicator._getUsageColor(display.value, indicator._diskSpaceColors)
          );"#;

pub(crate) const BROKEN_PATCHED_REFRESH_UPDATE: &str = r#"          // Primary: used percentage (always shown)
          const primaryValue = entry.usedPercent;
          const primaryUnit = "%";
          const primaryStyle = indicator._getUsageColor(primaryValue, indicator._diskSpaceColors);

          // Secondary: free space in GB (numeric display)
          const factor = getDataScaleFactor(indicator._dataScaleBase || "decimal");
          const freeInGb = entry.availableBytes / (factor * 1024);
          const secondaryValue = Math.round(freeInGb * 10) / 10;
          const secondaryUnit = "GB";

          indicator._diskSpaceBox.update_element_value(
            entry.filesystem,
            `${indicator._getValueFixed(primaryValue, "diskSpace")}`,
            primaryUnit,
            primaryStyle
          );
          indicator._diskSpaceBox.update_element_secondary_value(
            entry.filesystem,
            secondaryValue.toFixed(1),
            secondaryUnit
          );"#;

pub(crate) const SPACE_USED_PATCHED_REFRESH_UPDATE: &str = r#"          const primaryDisplay = buildDiskSpaceDisplay(entry, {
            monitor: "used",
            unitType: "perc",
            unitMeasure: indicator._diskSpaceUnitMeasure,
            scaleBase: indicator._dataScaleBase,
          });
          const freeDisplay = buildDiskSpaceDisplay(entry, {
            monitor: "free",
            unitType: "numeric",
            unitMeasure: "g",
            scaleBase: indicator._dataScaleBase,
          });
          const primaryStyle = indicator._getUsageColor(
            entry.usedPercent,
            indicator._diskSpaceColors
          );

          indicator._diskSpaceBox.update_element_value(
            entry.filesystem,
            `${indicator._getValueFixed(primaryDisplay.value, "diskSpace")}`,
            primaryDisplay.unit,
            primaryStyle
          );
          indicator._diskSpaceBox.update_element_secondary_value(
            entry.filesystem,
            `${indicator._getValueFixed(freeDisplay.value, "diskSpace")}`,
            freeDisplay.unit
          );"#;

/// Green -> yellow -> red disk usage colour helper injected into refreshers.js.
/// Mirrors [`crate::gradient_colors::get_disk_usage_percent_style`].
pub(crate) const DISK_USAGE_STYLE_HELPER: &str = r#"function getDiskUsagePercentStyle(value) {
  if (!Number.isFinite(value)) {
    return "";
  }

  const ratio = Math.max(0, Math.min(1, value / 100));
  const red = ratio <= 0.5 ? Math.round(510 * ratio) : 255;
  const green = ratio <= 0.5 ? 255 : Math.round(510 * (1 - ratio));

  return `color: rgb(${red}, ${green}, 0);`;
}"#;

/// Red -> yellow -> green free-space helper injected into refreshers.js.
/// Mirrors [`crate::gradient_colors::get_disk_free_space_style`].
pub(crate) const DISK_FREE_SPACE_STYLE_HELPER: &str = r#"function getDiskFreeSpaceStyle(available, total) {
  if (!Number.isFinite(available) || !Number.isFinite(total) || total <= 0) {
    return "";
  }

  const ratio = Math.max(0, Math.min(1, available / total));
  const red = ratio <= 0.5 ? 255 : Math.round(510 * (1 - ratio));
  const green = ratio <= 0.5 ? Math.round(510 * ratio) : 255;

  return `color: rgb(${red}, ${green}, 0);`;
}"#;

pub(crate) const DISK_ACTIVITY_HELPER_BODY: &str = r#"function getDiskSpaceActivityPercent(indicator, filesystem) {
  if (!indicator._diskSpaceActivitySamples) {
    indicator._diskSpaceActivitySamples = new Map();
  }

  try {
    const [ok, diskStatsContents] = GLib.file_get_contents("/proc/diskstats");
    if (!ok) {
      return 0;
    }

    const diskName = filesystem.replace(/^\/dev\//, "");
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
      .find((fields) => fields.length >= 13 && names.includes(fields[2]));

    if (!diskStatsLine) {
      return 0;
    }

    const ioTimeMs = parseInt(diskStatsLine[12], 10);
    if (!Number.isFinite(ioTimeMs)) {
      return 0;
    }

    const sampleTimeMs = GLib.get_monotonic_time() / 1000;
    const previousSample = indicator._diskSpaceActivitySamples.get(filesystem);

    indicator._diskSpaceActivitySamples.set(filesystem, {
      ioTimeMs,
      sampleTimeMs,
    });

    if (!previousSample || !Number.isFinite(previousSample.ioTimeMs)) {
      return 0;
    }

    const elapsedMs = Math.max(0, sampleTimeMs - previousSample.sampleTimeMs);
    const activeMs = Math.max(0, ioTimeMs - previousSample.ioTimeMs);

    return elapsedMs > 0 ? Math.min(100, (activeMs * 100) / elapsedMs) : 0;
  } catch (error) {
    return 0;
  }
}"#;

pub(crate) const ACTIVITY_PERCENT_FREE_GB_REFRESH_UPDATE: &str = r#"          if (!indicator._diskSpaceActivitySamples) {
            indicator._diskSpaceActivitySamples = new Map();
          }

          let activityPercent = 0;
          try {
            const [ok, diskStatsContents] = GLib.file_get_contents("/proc/diskstats");
            if (ok) {
              const diskName = entry.filesystem.replace(/^\/dev\//, "");
              const diskStatsLine = new TextDecoder()
                .decode(diskStatsContents)
                .split("\n")
                .map((line) => line.trim().split(/\s+/))
                .find((fields) => fields.length >= 13 && fields[2] === diskName);

              if (diskStatsLine) {
                const ioTimeMs = parseInt(diskStatsLine[12], 10);
                const sampleTimeMs = GLib.get_monotonic_time() / 1000;
                const previousSample = indicator._diskSpaceActivitySamples.get(
                  entry.filesystem
                );

                indicator._diskSpaceActivitySamples.set(entry.filesystem, {
                  ioTimeMs,
                  sampleTimeMs,
                });

                if (previousSample && Number.isFinite(ioTimeMs)) {
                  const elapsedMs = Math.max(
                    0,
                    sampleTimeMs - previousSample.sampleTimeMs
                  );
                  const activeMs = Math.max(
                    0,
                    ioTimeMs - previousSample.ioTimeMs
                  );
                  activityPercent = elapsedMs > 0
                    ? Math.min(100, (activeMs * 100) / elapsedMs)
                    : 0;
                }
              }
            }
          } catch (error) {
            activityPercent = 0;
          }

          const freeDisplay = buildDiskSpaceDisplay(entry, {
            monitor: "free",
            unitType: "numeric",
            unitMeasure: "g",
            scaleBase: indicator._dataScaleBase,
          });
          const primaryStyle = indicator._getUsageColor(
            activityPercent,
            indicator._diskSpaceColors
          );

          indicator._diskSpaceBox.update_element_value(
            entry.filesystem,
            `${indicator._getValueFixed(activityPercent, "diskSpace")}`,
            "%",
            primaryStyle
          );
          indicator._diskSpaceBox.update_element_secondary_value(
            entry.filesystem,
            `${indicator._getValueFixed(freeDisplay.value, "diskSpace")}`,
            freeDisplay.unit
          );"#;

pub(crate) const FREE_GB_PRIMARY_ACTIVITY_REFRESH_UPDATE: &str = r#"          const diskSpaceDisplay = buildDiskSpaceDisplay(entry, {
            monitor: "free",
            unitType: "numeric",
            unitMeasure: "g",
            scaleBase: indicator._dataScaleBase,
          });
          const activityPercent = getDiskSpaceActivityPercent(indicator, entry.devicePath);
          const primaryStyle = indicator._getUsageColor(entry.usedPercent, indicator._diskSpaceColors);

          indicator._diskSpaceBox.update_element_value(
            entry.filesystem,
            `${indicator._getValueFixed(diskSpaceDisplay.value, "diskSpace")}`,
            diskSpaceDisplay.unit,
            primaryStyle
          );
          indicator._diskSpaceBox.update_element_secondary_value(
            entry.filesystem,
            `${indicator._getValueFixed(activityPercent, "diskSpace")}`,
            "%"
          );"#;

pub(crate) const FIXED_REFRESH_UPDATE: &str = r#"          const diskSpaceUsageDisplay = buildDiskSpaceDisplay(entry, {
            monitor: "free",
            unitType: "numeric",
            unitMeasure: "g",
            scaleBase: indicator._dataScaleBase,
          });
          const activityPercent = getDiskSpaceActivityPercent(indicator, entry.devicePath);
          const primaryStyle = getDiskFreeSpaceStyle(
            entry.availableBytes,
            entry.availableBytes + entry.usedBytes
          );
          const activityStyle = getDiskUsagePercentStyle(activityPercent);

          indicator._diskSpaceBox.update_element_value(
            entry.filesystem,
            `${indicator._getValueFixed(diskSpaceUsageDisplay.value, "diskSpace")}`,
            diskSpaceUsageDisplay.unit,
            primaryStyle
          );
          indicator._diskSpaceBox.update_element_secondary_value(
            entry.filesystem,
            `${indicator._getValueFixed(activityPercent, "diskSpace")}`,
            "%",
            activityStyle
          );"#;

pub(crate) const USED_GB_ACTIVITY_REFRESH_UPDATE: &str = r#"          const diskSpaceDisplay = buildDiskSpaceDisplay(entry, {
            monitor: "used",
            unitType: "numeric",
            unitMeasure: "g",
            scaleBase: indicator._dataScaleBase,
          });
          const activityPercent = getDiskSpaceActivityPercent(indicator, entry.filesystem);
          const primaryStyle = indicator._getUsageColor(entry.usedPercent, indicator._diskSpaceColors);

          indicator._diskSpaceBox.update_element_value(
            entry.filesystem,
            `${indicator._getValueFixed(diskSpaceDisplay.value, "diskSpace")}`,
            diskSpaceDisplay.unit,
            primaryStyle
          );
          indicator._diskSpaceBox.update_element_secondary_value(
            entry.filesystem,
            `${indicator._getValueFixed(activityPercent, "diskSpace")}`,
            "%"
          );"#;

/// Marker proving refreshers.js already carries the current disk-space update.
pub(crate) const REFRESH_UPDATE_MARKER: &str =
    "const diskSpaceUsageDisplay = buildDiskSpaceDisplay(entry, {";

/// Shared prelude of the two upstream refresh forms; also the stale block the
/// migration removes when it precedes an already-applied usage patch.
pub(crate) const UPSTREAM_DISPLAY_BLOCK: &str = r#"          const display = buildDiskSpaceDisplay(entry, {
            monitor: indicator._diskSpaceMonitor,
            unitType: indicator._diskSpaceUnitType,
            unitMeasure: indicator._diskSpaceUnitMeasure,
            scaleBase: indicator._dataScaleBase,
          });

"#;

pub(crate) const CURRENT_UPSTREAM_UPDATE: &str = r#"          indicator._diskSpaceBox.update_element_value(
            entry.filesystem,
            display.isPercent
              ? `${display.value}`
              : `${indicator._getValueFixed(display.value)}`,
            display.unit,
            indicator._getUsageColor(display.value, indicator._diskSpaceColors)
          );"#;

pub(crate) const ORIGINAL_DISK_REFRESH_RESULT: &str = r#"        return {
          filesystem: device.device,
          usedBytes: Math.max(0, size - free),
          availableBytes: Math.max(0, free),
          usedPercent: size > 0 ? Math.round((100 * (size - free)) / size) : 0,
        };"#;

pub(crate) const FIXED_DISK_REFRESH_RESULT: &str = r#"        return {
          filesystem: device.mountPoint || device.device,
          devicePath: device.device,
          usedBytes: Math.max(0, size - free),
          availableBytes: Math.max(0, free),
          usedPercent: size > 0 ? Math.round((100 * (size - free)) / size) : 0,
        };"#;

pub(crate) const DISK_ROW_KEY_MARKER: &str = "devicePath: device.device,";

pub(crate) const ACTIVITY_HELPER_MARKER: &str =
    "function getDiskSpaceActivityPercent(indicator, filesystem)";
pub(crate) const COLOR_HELPER_MARKER: &str = "function getDiskUsagePercentStyle(value)";
pub(crate) const FREE_SPACE_COLOR_HELPER_MARKER: &str =
    "function getDiskFreeSpaceStyle(available, total)";
pub(crate) const REFRESH_FUNCTION_MARKER: &str =
    "export function refreshDiskSpaceValue(indicator) {";

// ── extension.js snippets ────────────────────────────────────────────────────

pub(crate) const ORIGINAL_EXTENSION_DISK_LIST: &str = r#"      this._diskDevices.forEach((device) => {
        if (device.stats) {
          this._diskStatsBox.add_element(device.device, device.displayName);
        }

        if (device.space) {
          this._diskSpaceBox.add_element(device.device, device.displayName);
        }
      });"#;

pub(crate) const FIXED_EXTENSION_DISK_LIST: &str = r#"      this._diskDevices.forEach((device) => {
        if (device.stats) {
          this._diskStatsBox.add_element(device.device, device.displayName);
        }

        if (device.space) {
          const diskSpaceKey = device.mountPoint || device.device;
          this._diskSpaceBox.add_element(diskSpaceKey, device.displayName);
        }
      });"#;

pub(crate) const EXTENSION_DISK_KEY_MARKER: &str =
    "const diskSpaceKey = device.mountPoint || device.device;";
