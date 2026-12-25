// Check the colours produced by the JavaScript that rm-monitor injects.

/**
 * Compare a colour with its expected value.
 * Parameters: actual - produced value; expected - required value.
 * Returns: nothing; throws on a mismatch.
 */
function check(actual, expected) {
  print(`actual=${actual} expected=${expected}`);
  if (actual !== expected)
    throw new Error(`expected ${expected}, got ${actual}`);
  print(null);
}

const GREEN = 'color: rgb(0, 255, 0);';
const YELLOW = 'color: rgb(255, 255, 0);';
const RED = 'color: rgb(255, 0, 0);';
const monitor = new Fixture();

check(rgbToStyle(12.5, 0, 0), 'color: rgb(13, 0, 0);');
check(rgbToStyle(-10, 300, 12.4), 'color: rgb(0, 255, 12);');

// Halfway to each range's limit is yellow, and the limit itself is red.
for (const [marker, limit] of [
  ['__cpu', 100], ['__ram', 64], ['__diskSpace', 100], ['__eth', 2000],
  ['__wlan', 2000], ['__gpu', 100], ['__gpuMem', 24],
]) {
  check(monitor._getUsageColor(0, [marker]), GREEN);
  check(monitor._getUsageColor(limit / 2, ['#ffffff', marker]), YELLOW);
  check(monitor._getUsageColor(limit * 2, [marker]), RED);
}
check(monitor._getUsageColor([0, 50, NaN], ['__cpu']), YELLOW);
check(monitor._getUsageColor(NaN, ['__cpu']), '');

check(getDiskUsagePercentStyle(0), GREEN);
check(getDiskUsagePercentStyle(50), YELLOW);
check(getDiskUsagePercentStyle(100), RED);
check(getDiskUsagePercentStyle(NaN), '');
check(getDiskFreeSpaceStyle(512, 512), GREEN);
check(getDiskFreeSpaceStyle(256, 512), YELLOW);
check(getDiskFreeSpaceStyle(19, 512), 'color: rgb(255, 19, 0);');
check(getDiskFreeSpaceStyle(0, 512), RED);
check(getDiskFreeSpaceStyle(1, 0), '');
check(getDiskFreeSpaceStyle(NaN, 512), '');
print('PASS gradient colours');
