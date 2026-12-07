import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const given = process.argv.slice(2);
const roots = given.length ? given : [join(dirname(fileURLToPath(import.meta.url)), '../../spi')];
const exceptionReach = /\b(try_term|global_locked|open_launch|runner::run|run_cell|mount_fs::(build|make_link|remove)|file_lock::locked)\b/;
const concatCall = /\^\^\s+[a-z_']+::[a-z_0-9']+\s+[(\[A-Za-z0-9"]/;
const showInArg = /\bsm'::show\b/;
const testHead = /^:# [a-z_0-9']+ =\s*$/;
const staticHead = /^:# [a-z_0-9']+ static =/;
const missingFilter = /\blistm::filter\b/;
const bareQualifiedInSome = /\|\s*Some [a-z_0-9']+::[A-Z][A-Za-z0-9_]*\s*=>/;
const realField = /(^:== .*[{;]\s*real\s*:)|(:= real\s*=)/;

function files(dir) {
  const out = [];
  for (const name of readdirSync(dir)) {
    const p = join(dir, name);
    const st = statSync(p);
    if (st.isDirectory()) { if (!/^(\.|_build|deps|node_modules|target)/.test(name)) out.push(...files(p)); }
    else if (name.endsWith('.spi')) out.push(p);
  }
  return out;
}

let findings = 0;
const report = (text) => { console.log(text); findings++; };
for (const root of roots) {
  for (const f of statSync(root).isDirectory() ? files(root) : [root]) {
    const lines = readFileSync(f, 'utf8').split('\n');
    const hasTests = lines.some((l) => testHead.test(l));
    if (hasTests && !lines.some((l) => staticHead.test(l))) report(`${f}:1: has :# test cells but no ':# <module> static =' prelude cell, so testing:: and later modules can be unbound in its tests (MODULE-ORDER-TEST-ONLY-REFS)`);
    for (let i = 0; i < lines.length; i++) {
      const line = lines[i];
      const def = line.match(/^:~ ([a-z_][a-z_0-9']*) /);
      if (def) {
        const name = def[1];
        const bodyLines = [line.slice(line.indexOf('=') + 1)];
        for (let j = i + 1; j < lines.length && (lines[j].startsWith(' ') || lines[j] === ''); j++) bodyLines.push(lines[j]);
        const self = new RegExp(`(^|[^\\w':.])${name.replace(/'/g, "\\'")}(?![\\w'])`);
        const unquoted = bodyLines.map((b) => b.replace(/"(?:[^"\\]|\\.)*"/g, '""'));
        if (unquoted.some((b) => self.test(b))) report(`${f}:${i + 1}: '${name}' calls itself but is declared ':~ ${name}' without '^' (recursive defs need ':~ ^ ${name}'); without it every test cell can report its names unbound`);
      }
      if (missingFilter.test(line)) report(`${f}:${i + 1}: listm has no filter: use listm::rev (listm::fold (\\ acc x => ? keep x ?> x :: acc |: acc) [] xs)`);
      if (bareQualifiedInSome.test(line)) report(`${f}:${i + 1}: a qualified nullary constructor inside Some needs parentheses: Some (module::Name) =>`);
      const code = line.replace(/"(?:[^"\\]|\\.)*"/g, '""');
      if (/(?:^|[(=,]) *\(\) *=>/.test(code)) report(`${f}:${i + 1}: a lambda without its backslash ('( () =>' or '= () =>'): a shell or script edit probably ate the '\\'; write '\\ () =>'`);
      if (/^:[~=] (\^ )?[a-z_][a-z_0-9']* \* [a-z]( [a-z])*\. /.test(line)) report(`${f}:${i + 1}: a generic marker without its backslash (' * t.'): write '\\* t.'`);
      if (realField.test(line)) report(`${f}:${i + 1}: 'real' is a Spiral keyword and cannot name a record field (name it real_code)`);
      if (!line.startsWith(':# ') && concatCall.test(line)) report(`${f}:${i + 1}: '^^ module::call args' in a definition can hit the forall trap once an export reaches it (cell_totals 11-25): bind the call first or use sm'::concat_list "" [ ... ]`);
      if (!line.startsWith(':# ')) continue;
      const directive = i > 0 ? lines[i - 1] : '';
      let j = i + 1;
      const body = [];
      while (j < lines.length && (lines[j].startsWith(' ') || lines[j] === '')) { if (lines[j]) body.push([j, lines[j]]); j++; }
      const isGleam = directive.startsWith('///> gleam');
      if (isGleam && !directive.includes('exception') && body.some(([, t]) => exceptionReach.test(t))) report(`${f}:${i + 1}: test reaches try_term/runner/locks without '-d exception=...' on its ///> gleam line`);
      for (const [n, t] of body) {
        if (concatCall.test(t)) report(`${f}:${n + 1}: inline '^^ module::call args' in a test cell (forall trap): bind the call to a typed helper first`);
        if (showInArg.test(t)) report(`${f}:${n + 1}: sm'::show in a test cell (forall trap in argument position)`);
      }
    }
  }
}
console.log(`spi-trap-lint: ${findings} finding(s)`);
process.exit(findings ? 1 : 0);
