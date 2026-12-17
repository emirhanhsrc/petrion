// Fails when a text passed to t() has no translation, or placeholders differ.
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const strings = JSON.parse(readFileSync('src/locales/strings.json', 'utf8'));
const files = (dir) => readdirSync(dir, { withFileTypes: true })
  .flatMap((e) => (e.isDirectory() ? files(join(dir, e.name)) : [join(dir, e.name)]));
const problems = [];
const need = (key, file) => key in strings || problems.push(`${file}: missing "${key}"`);

for (const file of files('src').filter((f) => /\.jsx?$/.test(f))) {
  for (const [, key] of readFileSync(file, 'utf8').matchAll(/\bt\('((?:[^'\\]|\\.)*)'/g)) need(key, file);
}
// Rust passes many keys through variables, so take every message-like literal.
for (const file of ['app.rs', 'automation.rs', 'device/mod.rs', 'protocol/features.rs']) {
  const source = readFileSync(join('src-tauri/src', file), 'utf8').split('#[cfg(test)]')[0];
  for (const [, key] of source.matchAll(/"([^"\n]*(?:[çğıöşüÇĞİÖŞÜ]|[a-z]\.)[^"\n]*)"/g)) {
    if (!/\.(json|png)|^\{|^[a-z_.]+$|^x-apple/.test(key)) need(key, file);
  }
}
// Scripts fill this file, so only its explicit i18n::t calls are messages.
for (const [, key] of readFileSync('src-tauri/src/platform/actions.rs', 'utf8').matchAll(/i18n::t\("([^"]*)"\)/g)) {
  need(key, 'platform/actions.rs');
}
for (const [key, row] of Object.entries(strings)) {
  const slots = (s) => [...s.matchAll(/\{\w+\}/g)].map((m) => m[0]).sort().join();
  row.forEach((text, i) => slots(text) === slots(key) || problems.push(`placeholders differ in "${key}" [${i}]`));
}
if (problems.length) {
  console.error(problems.join('\n'));
  process.exit(1);
}
console.log(`${Object.keys(strings).length} texts translated`);
