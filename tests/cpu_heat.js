import {installCpuHeat} from './cpuHeat.js';

const local = 'AMD Ryzen 7 7800X3D 8-Core Processor';
for (const [model, cases, critical] of ARGV[0] === "30" ? [
    [local, [["58999", ""], ["59000", "59°"], ["58000", ""]]],
    ["Intel", [["69999", ""], ["70000", "70°"]], "100000"],
] : [
    [local, [['83999', ''], ['84000', '84°'], ['88750', '89°'], ['91000', '91°'],
             ['70000', ''], ['bad', ''], [null, '']]],
    ['AMD Ryzen 9 7950X3D', [['84000', '84°']]],
    ['AMD Ryzen 5 5600', [['84999', ''], ['85000', '85°']]],
    ['AMD Ryzen 5 5600X', [['89999', ''], ['90000', '90°']]],
    ['AMD Ryzen 7 9800X3D', [['89000', ''], ['90000', '90°']]],
    ['AMD Ryzen 7 9800X3Dextra', [['95000', '']]],
    ['Intel(R) Core(TM) i7-13700K', [['94999', ''], ['95000', '95°']], '100000'],
    ['Intel', [['81999', ''], ['82000', '82°'], [null, '']], '87000'],
    ['Intel', [['100000', '']], 'bad'],
    ['Unknown', [['99000', '']]],
]) {
    const label = {visible: false, text: ''};
    let reading;
    const indicator = {
        _cpuHeat: label,
        _cpuValue: {visible: true, connect: () => 1},
        _loadFile: async path => {
            const value = {
                '/proc/cpuinfo': 'model name : ' + model,
                '/temp1_input': reading,
                '/temp1_crit': critical,
            }[path];
            if (value == null)
                throw Error('unavailable');
            return new TextEncoder().encode(value);
        },
        _runRefreshTask: (_, callback) => callback(),
    };
    const name = critical ? 'coretemp: Package id 0' : 'k10temp: Tctl';
    await installCpuHeat(indicator, new Map([[name, '/temp1_input']]));
    for (const [input, expected] of cases) {
        reading = input;
        await indicator._refreshHeat?.();
        if ((label.visible ? label.text : '') !== expected)
            throw Error(JSON.stringify({model, input, expected, label}));
    }
}
