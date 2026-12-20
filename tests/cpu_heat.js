import {installCpuHeat} from './cpuHeat.js';

const local = 'AMD Ryzen 7 7800X3D 8-Core Processor';
for (const [model, cases] of [
    [local, [['83999', ''], ['84000', '84°'], ['88750', '89°'], ['91000', '91°'],
             ['70000', ''], ['bad', ''], [null, '']]],
    ['Unknown', [['99000', '']]],
]) {
    const label = {visible: false, text: ''};
    let reading;
    const indicator = {
        _cpuHeat: label,
        _cpuValue: {visible: true, connect: () => 1},
        _loadFile: async path => new TextEncoder().encode(
            path === '/proc/cpuinfo' ? 'model name : ' + model : reading),
        _runRefreshTask: (_, callback) => callback(),
    };
    await installCpuHeat(indicator, new Map([['k10temp: Tctl', '/cpu']]));
    for (const [input, expected] of cases) {
        reading = input;
        await indicator._refreshHeat?.();
        if ((label.visible ? label.text : '') !== expected)
            throw Error(JSON.stringify({model, input, expected, label}));
    }
}
