import GLib from 'gi://GLib';
import {installTimerRecovery} from './timerRecovery.js';

/** Throw when a condition is false.
 * Parameters: condition - value to test; message - failure text.
 * Returns: None. */
const check = (condition, message) => {
    print(`condition=${condition} message=${message}`);
    if (!condition)
        throw Error(message);
    print('None');
};

/** Start a source that never fires during the test.
 * Parameters: None.
 * Returns: GLib source id. */
const start = () => {
    print('parameters=none');
    const id = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 60000, () => GLib.SOURCE_CONTINUE);
    print(id);
    return id;
};

/** Report whether a source is still attached.
 * Parameters: id - GLib source id.
 * Returns: true while the source is attached. */
const alive = id => {
    print(`id=${id}`);
    const result = Boolean(id && GLib.MainContext.default().find_source_by_id(id));
    print(result);
    return result;
};

const locks = new Set();
let destroyed = null;
let sampleStarts = 0;
let ran = 0;
const outputs = [];
const indicator = {
    _refreshTaskRunner: {
        _refreshTaskLocks: locks,
        run(key, callback) {
            if (locks.has(key))
                return;
            locks.add(key);
            callback();
        },
    },
    _mainTimer: start(),
    _topSampleTimer: start(),
    _topWalkSource: null,
    _topLiveTimer: start(),
    _flashTimeoutId: start(),
    menu: {isOpen: true},
    connect(name, callback) {
        destroyed = name === 'destroy' ? callback : destroyed;
    },
    _refreshTimeChanged() {
        check(!this._mainTimer, 'The dead main timer id must be cleared first');
        this._mainTimer = start();
    },
    _topUsersStop() {
        for (const key of ['_topSampleTimer', '_topLiveTimer', '_topWalkSource']) {
            if (this[key])
                check(GLib.Source.remove(this[key]), `${key} must be live when removed`);
            this[key] = null;
        }
    },
    _topUsersStart() {
        sampleStarts++;
        this._topSampleTimer = start();
    },
    _topLiveStart() {
        this._topLiveTimer ??= start();
    },
    _flashSyncTimer() {
        this._flashTimeoutId ||= start();
    },
    // The completion callback never arrives, like one GJS has blocked.
    _topSpawnAsync(_argv, _onOutput) {},
};
const timers = ['_mainTimer', '_topSampleTimer', '_topLiveTimer', '_flashTimeoutId'];

let now = 0;
installTimerRecovery(indicator, () => now);
const tick = () => indicator._recoveryClock.notify('clock');

const healthy = timers.map(key => indicator[key]);
tick();
check(timers.every((key, i) => indicator[key] === healthy[i]), 'Live timers must be left alone');

for (const key of timers) {
    const old = indicator[key];
    GLib.Source.remove(old);
    tick();
    check(alive(indicator[key]) && indicator[key] !== old, `${key} must be restarted`);
}
check(sampleStarts === 1, 'Only a dead sampler restarts sampling');

indicator._topWalkSource = start();
GLib.Source.remove(indicator._topWalkSource);
tick();
check(sampleStarts === 2 && alive(indicator._topLiveTimer), 'A dead process walk restarts sampling');

const run = () => indicator._refreshTaskRunner.run('gpu', () => ran++);
run();
now = 29;
run();
check(ran === 1, 'A task that may still be running must keep its lock');
now = 31;
run();
check(ran === 2, 'A task that never finished must release its lock');

indicator._topSpawnAsync(['nvidia-smi'], output => outputs.push(output));
tick();
check(outputs.length === 0, 'A recent sampler command must stay pending');
now = 62;
tick();
tick();
check(outputs.length === 1 && outputs[0] === null, 'A lost sampler command must settle once');

destroyed();
check(!indicator._recoveryClock, 'Destroying the indicator must release the clock');
print('PASS timer recovery');
