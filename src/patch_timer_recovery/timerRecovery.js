import GLib from 'gi://GLib';
import GnomeDesktop from 'gi://GnomeDesktop?version=4.0';

// Recovery messages use console.warn because print() does not reach the journal.
// GJS refuses to run JavaScript while it is collecting garbage. A refused timer
// callback returns false, so GLib removes the timer, and a refused completion
// callback leaves its task marked as running. Neither recovers by itself.
const STALE_SECONDS = 30;

/** Read the monotonic clock.
 * Parameters: None.
 * Returns: seconds since an arbitrary start. */
const monotonicSeconds = () => GLib.get_monotonic_time() / 1000000;

/** Check for a stored source id whose source GLib has already removed.
 * Parameters: id - GLib source id, or a falsy value when stopped on purpose.
 * Returns: true when the source is gone. */
const isDead = id =>
    Boolean(id) && !GLib.MainContext.default().find_source_by_id(id);

/** Restart every indicator timer that GLib has removed.
 * Parameters: indicator - Resource Monitor instance.
 * Returns: names of the timers that were restarted. */
const restartTimers = indicator => {
    const dead = ['_mainTimer', '_topSampleTimer', '_topWalkSource', '_topLiveTimer', '_flashTimeoutId']
        .filter(key => isDead(indicator[key]));
    // Clear the ids first: removing a dead source logs a GLib critical.
    for (const key of dead)
        indicator[key] = null;

    if (dead.includes('_mainTimer'))
        indicator._refreshTimeChanged();
    if (dead.includes('_topSampleTimer') || dead.includes('_topWalkSource')) {
        indicator._topUsersStop();
        indicator._topUsersStart();
    }
    if (indicator.menu?.isOpen)
        indicator._topLiveStart?.();
    if (dead.includes('_flashTimeoutId'))
        indicator._flashSyncTimer();
    return dead;
};

/** Let a refresh task run again when its previous run never finished.
 * Parameters: runner - RefreshTaskRunner instance; seconds - clock function.
 * Returns: None. */
const expireTaskLocks = (runner, seconds) => {
    const run = runner.run.bind(runner);
    const startedAt = new Map();
    runner.run = (key, callback) => {
        const locks = runner._refreshTaskLocks;
        if (locks.has(key) && seconds() - startedAt.get(key) > STALE_SECONDS) {
            console.warn(`[Resource_Monitor] Released stuck task: ${key}`);
            locks.delete(key);
        }
        if (!locks.has(key))
            startedAt.set(key, seconds());
        return run(key, callback);
    };
};

/** Track process-sampler commands so a lost completion can be settled.
 * Parameters: indicator - Resource Monitor instance; seconds - clock function.
 * Returns: function that settles overdue commands with no output. */
const trackCommands = (indicator, seconds) => {
    const pending = new Map();
    const spawn = indicator._topSpawnAsync?.bind(indicator);
    if (spawn) {
        indicator._topSpawnAsync = (argv, onOutput) => {
            const settle = output => {
                if (pending.delete(settle))
                    onOutput(output);
            };
            pending.set(settle, seconds());
            return spawn(argv, settle);
        };
    }
    return () => {
        for (const [settle, startedAt] of [...pending]) {
            if (seconds() - startedAt > STALE_SECONDS) {
                console.warn('[Resource_Monitor] Released stuck process sampler');
                settle(null);
            }
        }
    };
};

/** Keep the indicator refreshing after GJS drops one of its callbacks.
 * Parameters: indicator - Resource Monitor instance; seconds - clock function.
 * Returns: None. */
export const installTimerRecovery = (indicator, seconds = monotonicSeconds) => {
    print('indicator=ResourceMonitor');
    expireTaskLocks(indicator._refreshTaskRunner, seconds);
    const settleOverdue = trackCommands(indicator, seconds);

    // The wall clock runs on a native timer, which a refused callback cannot stop.
    // A JavaScript watchdog timer could be dropped in the same way.
    const clock = new GnomeDesktop.WallClock();
    indicator._recoveryClock = clock;
    const handler = clock.connect('notify::clock', () => {
        if (indicator._destroyed)
            return;
        settleOverdue();
        const restarted = restartTimers(indicator);
        if (restarted.length)
            console.warn(`[Resource_Monitor] Restarted stopped timers: ${restarted.join(', ')}`);
    });
    indicator.connect('destroy', () => {
        clock.disconnect(handler);
        indicator._recoveryClock = null;
    });
    print('None');
};
