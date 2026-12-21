import GLib from 'gi://GLib';

const installedMargin = 5;
const override = GLib.getenv('U2TSSM_CPU_TEMP_MARGIN_C');
const margin = /^[0-9]{1,3}$/.test(override) ? Number(override) : installedMargin;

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
const nearLimit = (reading, limit) => reading >= (limit - margin) * 1000;

// AMD desktop specifications, Max. Operating Temperature (Tjmax), in °C.
const ryzenLimits = new Map([
    ['3600', 95], ['5600', 90], ['5600X', 95],
    ['5700X', 90], ['5700X3D', 90], ['5800X', 90], ['5800X3D', 90],
    ['5900X', 90], ['5950X', 90],
    ['7600', 95], ['7600X', 95], ['7700', 95], ['7700X', 95],
    ['7800X3D', 89], ['7900X', 95], ['7900X3D', 89],
    ['7950X', 95], ['7950X3D', 89],
    ['9600X', 95], ['9700X', 95], ['9800X3D', 95],
    ['9900X', 95], ['9950X', 95], ['9950X3D', 95],
]);

/** Extract the exact Ryzen SKU, retaining suffixes.
 * Parameters: bytes - Linux cpuinfo data.
 * Returns: SKU or undefined.
 */
const parseRyzen = bytes =>
    /^model name\s*:\s*AMD Ryzen [3579]\s+(\S+)/m.exec(decoder.decode(bytes))?.[1];

/** Require a usable junction limit and package path.
 * Parameters: path - input filename, limit - model or driver limit in Celsius.
 * Returns: sensor descriptor or null.
 */
const packageSensor = (path, limit) =>
    path && Number.isFinite(limit) && limit > 0 ? {path, limit} : null;

/** Resolve the processor and matching package sensor.
 * Parameters: indicator - Resource Monitor instance, sensors - discovered names and paths.
 * Returns: sensor path and limit or null when unavailable.
 */
const findSensor = async (indicator, sensors) => {
    const intel = sensors.get('coretemp: Package id 0');
    if (intel) {
        // Linux coretemp exposes this package's Tjmax in tempN_crit.
        const critical = await indicator._loadFile(intel.replace(/_input$/, '_crit'));
        return packageSensor(intel, parseReading(critical) / 1000);
    }
    const model = parseRyzen(await indicator._loadFile('/proc/cpuinfo'));
    return packageSensor(sensors.get('k10temp: Tctl'), ryzenLimits.get(model));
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

/** Pulse only while the temperature actor is on screen.
 * Parameters: label - CPU temperature label.
 * Returns: None.
 */
const bindPulse = label => {
    let timer = 0;
    const stop = () => {
        if (timer)
            GLib.Source.remove(timer);
        timer = 0;
    };
    label.connect('destroy', stop);
    label.connect('notify::mapped', () => {
        if (!label.mapped) {
            stop();
            return;
        }
        // Match the RAM/disk one-second half-period without dimming the text.
        const interval = 50;
        let elapsed = 0;
        label.style = 'color: rgb(255, 0, 0);';
        timer = GLib.timeout_add(GLib.PRIORITY_DEFAULT, interval, () => {
            elapsed = (elapsed + interval) % 2000;
            const white = Math.round(255 * (1000 - Math.abs(1000 - elapsed)) / 1000);
            label.style = `color: rgb(255, ${white}, ${white});`;
            return GLib.SOURCE_CONTINUE;
        });
    });
};

/** Register the warning when Resource Monitor discovers a CPU sensor.
 * Parameters: indicator - panel instance, sensors - discovered names and paths.
 * Returns: None.
 */
export async function installCpuHeat(indicator, sensors) {
    print('indicator=<Resource Monitor> sensors=' + JSON.stringify([...sensors]));
    const sensor = await findSensor(indicator, sensors).catch(() => null);
    if (sensor && !indicator._destroyed) {
        bindPulse(indicator._cpuHeat);
        indicator._cpuValue.connect('notify::visible', () => {
            if (!indicator._cpuValue.visible)
                indicator._cpuHeat.visible = false;
        });
        indicator._refreshHeat = () =>
            indicator._runRefreshTask('cpu-heat', () => refresh(indicator, sensor));
    }
    print('None');
}
