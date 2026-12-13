// Run with node scripts/tests/vice-recorder.cjs. Add -Demo to test PowerShell output too.
'use strict';

const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const tools = path.join(__dirname, '../../tools');
const html = fs.readFileSync(path.join(tools, 'vice-recorder.html'), 'utf8');
const scripts = [...html.matchAll(/<script>([\s\S]*?)<\/script>/g)];
assert.equal(scripts.length, 1);
assert.match(html, /connect-src 'none'/);
assert.doesNotMatch(html, /<script[^>]+src=|<link[^>]+href=|fetch\(|XMLHttpRequest|localStorage|innerHTML/i);

// Use the real inline script, including its startup, chart and file selection handlers.
function element() {
  return {
    children: [],
    style: { setProperty() {} },
    classList: { add() {}, remove() {} },
    setAttribute(name, value) { this[name] = value; },
    appendChild(child) { this.children.push(child); },
    replaceChildren() { this.children = []; }
  };
}
const ids = Object.fromEntries([...html.matchAll(/\sid="([\w-]+)"/g)].map(m => [m[1], element()]));
const document = { getElementById: id => ids[id], createElement: element, createElementNS: element };
const page = vm.createContext({ document, window: { addEventListener() {} } });
vm.runInContext(scripts[0][1], page);
const { parseCSV, openFile, lineData, nearest } = page;
const lanes = () => ids.charts.children;
const jump = index => lanes()[index].children[2];

assert.equal(ids.source.textContent, 'Synthetic example');
assert.equal(ids.scrub.max, 120);
assert.equal(lanes().length, 6);
assert.equal(ids.details.children.length, 4);

// Preserve the original recorder's column order, units and seven-digit fractional seconds.
const header = 'Time,CPU_pct,AvailableRAM_MiB,FreeCommit_MiB,GamePrivate_MiB,GameWorkingSet_MiB,GPU_C,GPU_W,GPU_busy_pct,GPU_clock_MHz,GPU_used_MiB';
const sample = (i, cpu = 12.5, ram = 8192, load = 70) =>
  [new Date(i * 3000).toISOString().replace('Z', '0000+00:00'), cpu, ram, 32768, 3072, 1024, 63, 144.5, load, 1900, 5120].join(',');
const gpuMissing = sample(1).split(',').slice(0, 6).concat(['N/A', '[N/A]', '', '[Not Supported]', 'N/A']).join(',');
const csv = '\uFEFF' + [header, sample(0, 0, 4096, 95), gpuMissing, sample(2, 71, 2048), sample(3), ''].join('\r\n');
const { rows, missing, skipped } = parseCSV(csv);
assert.deepEqual([rows.length, missing, skipped], [4, 1, 0]);
assert.deepEqual(Array.from(rows[0]), [0, 0, 4096, 32768, 3072, 1024, 63, 144.5, 95, 1900, 5120]);
assert.deepEqual(Array.from(rows[1].slice(6)), Array(5).fill(null));
assert.equal(rows[3][0], 9000);
assert.equal(nearest(rows, 5400), 2);
assert.equal(nearest(rows, 10000), 3);
assert.equal(lineData(rows, 8, '%', 9000, 12000).d.split('M').length - 1, 2, 'missing readings break the line');
assert.equal(lineData([rows[0], rows[3]], 1, '%', 9000, 4000).d.split('M').length - 1, 2, 'time gaps break the line');

const invalid = [
  sample(0), sample(1), sample(2, -1), sample(2, 101), sample(2, '1e2'), sample(2, '=42'),
  sample(2, 'NaN'), sample(2, 'Infinity'), sample(2, 25, 512, 101), sample(2).replace(/^.*?T/, 'badT'),
  sample(2).split(',')[0] + ',N/A'.repeat(10), 'x'.repeat(513), sample(2).slice(0, -6)
];
const recovered = parseCSV([header, sample(1), ...invalid, sample(2)].join('\n'));
assert.deepEqual([recovered.skipped, recovered.rows.length], [invalid.length, 2]);
assert.throws(() => parseCSV('wrong header\n' + sample(1)), /header/);
assert.throws(() => parseCSV(header + '\npartial'), /No complete readings/);
const limit = [header, ...Array.from({ length: 12000 }, (_, i) => sample(i))].join('\n');
assert.equal(parseCSV(limit + '\n').rows.length, 12000);
assert.throws(() => parseCSV(limit + '\n' + sample(12000)), /12,000/);
assert.throws(() => parseCSV('x'.repeat(4 * 1024 * 1024 + 1)), /4 MiB/);

const file = (name, content) => ({ name, size: Buffer.byteLength(content), text: async () => content });

async function checkFiles() {
  await openFile([file('session.csv', csv)]);
  assert.equal(ids.source.textContent, 'Local recording');
  assert.equal(ids.scrub.value, 3);
  jump(1).onclick();
  assert.equal(ids.scrub.value, 0, 'peak GPU load');
  jump(4).onclick();
  assert.equal(ids.scrub.value, 2, 'low available RAM');
  assert.equal(ids.elapsed.textContent, '+00:00:06');
  assert.equal(lanes()[4].children[0].children[1].textContent, (2).toLocaleString() + ' GiB');
  ids.scrub.value = '1';
  ids.scrub.oninput();
  assert.equal(lanes()[1].children[0].children[1].textContent, '—');

  const single = file('single.csv', header + '\n' + gpuMissing);
  await openFile([single]);
  assert.equal(ids.scrub.disabled, true);
  assert.equal(jump(1).disabled, true);
  const previous = lanes()[0];
  let read = false;
  const oversized = { name: 'large.csv', size: 4194305, text() { read = true; } };
  for (const files of [[oversized], [file('bad.txt', csv)], [file('bad.csv', 'bad')], [single, single]]) {
    await openFile(files);
    assert.equal(lanes()[0], previous);
    assert.match(ids.message.textContent, /Previous charts kept/);
  }
  assert.equal(read, false, 'oversized files must be rejected before reading');

  // A late file read cannot replace a more recent selection.
  let finish;
  const pending = openFile([{ ...single, text: () => new Promise(resolve => { finish = resolve; }) }]);
  ids.example.onclick();
  finish(csv);
  await pending;
  assert.equal(ids.source.textContent, 'Synthetic example');
  assert.equal(ids.scrub.max, 120);
}

// Explicitly opt in to generating a CSV. Never invoke the live recording mode.
async function checkPowerShellDemo() {
  const { execFileSync } = require('node:child_process');
  const directory = fs.mkdtempSync(path.join(require('node:os').tmpdir(), 'vice-recorder-'));
  try {
    execFileSync('pwsh', ['-NoProfile', '-NonInteractive', '-File', path.join(tools, 'Record-Session.ps1'),
      '-Demo', '-OutputDirectory', directory], { windowsHide: true, timeout: 30000 });
    const files = fs.readdirSync(directory);
    assert.equal(files.length, 1);
    assert.match(files[0], /^example-.*\.csv$/);
    const content = fs.readFileSync(path.join(directory, files[0]), 'utf8');
    const result = parseCSV(content);
    assert.deepEqual([result.rows.length, result.missing, result.skipped], [121, 0, 0]);
    assert.ok(result.rows.every((row, i) => row[0] === result.rows[0][0] + 3000 * i));
    await openFile([file(files[0], content)]);
    assert.equal(ids.source.textContent, 'Synthetic example');
    assert.equal(ids.scrub.max, 120);
    assert.equal(ids.message.className, '');
  } finally {
    for (const name of fs.readdirSync(directory)) {
      if (/^example-.*\.csv$/.test(name)) fs.unlinkSync(path.join(directory, name));
    }
    fs.rmdirSync(directory);
  }
}

async function main() {
  await checkFiles();
  console.log('Session replay passed CSV, bounds, missing data, linked chart and file selection checks.');
  if (process.argv.includes('-Demo')) {
    await checkPowerShellDemo();
    console.log('PowerShell demo passed with 121 synthetic readings.');
  }
}
main().catch(error => { console.error(error); process.exitCode = 1; });
