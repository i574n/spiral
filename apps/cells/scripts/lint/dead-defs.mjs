import { readFileSync, readdirSync } from 'node:fs';
import { join, basename, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const spiDir = process.argv[2] ?? join(dirname(fileURLToPath(import.meta.url)), '../../spi');
const spis = readdirSync(spiDir).filter(f => f.endsWith('.spi')).map(f => ({ mod: basename(f, '.spi'), text: readFileSync(join(spiDir, f), 'utf8') }));
const esc = s => s.replace(/[.*+?^${}()|[\]\\']/g, '\\$&');

const defs = [];
for (const { mod, text } of spis) {
  const lines = text.split('\n');
  let inTest = false;
  lines.forEach((l, i) => {
    if (/^:#/.test(l)) inTest = true; else if (/^:[~=]/.test(l)) inTest = false;
    const m = l.match(/^:[~=] (?:\^ )?([a-z_][A-Za-z0-9_']*)\b/);
    if (m && !inTest) defs.push({ mod, name: m[1], line: i });
  });
}
const testRanges = new Map();
for (const { mod, text } of spis) {
  const lines = text.split('\n'), mask = []; let inTest = false;
  lines.forEach(l => { if (/^:#/.test(l)) inTest = true; else if (/^:[~=]/.test(l) || /^:</.test(l)) inTest = false; mask.push(inTest); });
  testRanges.set(mod, { lines, mask });
}
const out = [];
for (const d of defs) {
  const qual = new RegExp(`\\b${esc(d.mod)}::${esc(d.name)}\\b`), bare = new RegExp(`(?<![A-Za-z0-9_':])${esc(d.name)}(?![A-Za-z0-9_'])`);
  let live = 0, testOnly = 0;
  for (const { mod } of spis) {
    const { lines, mask } = testRanges.get(mod);
    lines.forEach((l, i) => {
      if (mod === d.mod && i === d.line) return;
      const hit = qual.test(l) || (mod === d.mod && bare.test(l));
      if (hit) { if (mask[i]) testOnly++; else live++; }
    });
  }
  if (!live) out.push({ ...d, testOnly });
}
for (const d of out.sort((a, b) => a.mod.localeCompare(b.mod) || a.line - b.line)) console.log(`${d.mod}\t${d.line + 1}\t${d.name}\t${d.testOnly ? 'test-only ' + d.testOnly : 'none'}`);
console.error(`defs ${defs.length}, uncalled ${out.length} (test-only ${out.filter(d => d.testOnly).length}, none ${out.filter(d => !d.testOnly).length})`);
