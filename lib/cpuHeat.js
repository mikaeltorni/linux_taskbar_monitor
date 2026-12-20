const decoder = new TextDecoder();

/** Parse one hwmon reading in millidegrees Celsius.
 * Parameters: bytes - raw sensor data.
 * Returns: integer millidegrees or NaN for malformed data.
 */
const parseReading = bytes => {
    const raw = decoder.decode(bytes).trim();
    return /^-?\d+$/.test(raw) ? Number(raw) : NaN;
};

/** Check the unrounded distance to the junction limit.
 * Parameters: reading - millidegrees, limit - Tjmax in Celsius.
 * Returns: whether the warning should be displayed.
 */
const nearLimit = (reading, limit) => reading >= (limit - 5) * 1000;

/** Resolve the processor and matching package sensor.
 * Parameters: indicator - Resource Monitor instance, sensors - discovered names and paths.
 * Returns: sensor path and limit or null when unavailable.
 */
const findSensor = async (indicator, sensors) => {
    const info = decoder.decode(await indicator._loadFile('/proc/cpuinfo'));
    const model = /^model name\s*:\s*(.+)$/m.exec(info)?.[1];
    const path = sensors.get('k10temp: Tctl');
    return path && /^AMD Ryzen 7 7800X3D\b/.test(model) ? {path, limit: 89} : null;
};

/** Refresh a warning without delaying CPU usage updates.
 * Parameters: indicator - panel instance, sensor - package path and limit.
 * Returns: None.
 */
const refresh = async (indicator, sensor) => {
    let reading;
    try {
        reading = parseReading(await indicator._loadFile(sensor.path));
    } catch {
        reading = NaN;
    }
    if (indicator._destroyed)
        return;

    const label = indicator._cpuHeat;
    const hot = nearLimit(reading, sensor.limit);
    label.text = hot ? Math.round(reading / 1000) + '°' : '';
    label.visible = hot && indicator._cpuValue.visible;
};

/** Register the warning when Resource Monitor discovers a CPU sensor.
 * Parameters: indicator - panel instance, sensors - discovered names and paths.
 * Returns: None.
 */
export async function installCpuHeat(indicator, sensors) {
    print('indicator=<Resource Monitor> sensors=' + JSON.stringify([...sensors]));
    const sensor = await findSensor(indicator, sensors).catch(() => null);
    if (sensor && !indicator._destroyed) {
        indicator._cpuValue.connect('notify::visible', () => {
            if (!indicator._cpuValue.visible)
                indicator._cpuHeat.visible = false;
        });
        indicator._refreshHeat = () =>
            indicator._runRefreshTask('cpu-heat', () => refresh(indicator, sensor));
    }
    print('None');
}
