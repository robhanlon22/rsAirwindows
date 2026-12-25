import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import assert from 'node:assert/strict';
import { fileURLToPath } from 'node:url';

process.chdir(fileURLToPath(new URL('..', import.meta.url)));
const read = (file) => readFileSync(file, 'utf8').replaceAll('\r', '');
const effects = JSON.parse(
  execFileSync(
    'cargo',
    ['run', '--locked', '-q', '-p', 'airwindows-manual', '--bin', 'export_catalog'],
    { encoding: 'utf8', maxBuffer: 8 * 1024 * 1024 }
  )
);
const names = new Set(effects.map((e) => e.name));
const slugs = new Set(effects.map((e) => e.name.toLowerCase()));
assert.equal(slugs.size, effects.length, 'Each plug-in needs a unique URL');

function editorial(file) {
  const data = JSON.parse(read('src/data/' + file + '.json'));
  for (const name of Object.keys(data)) assert(names.has(name), 'Unknown ' + file + ' key ' + name);
  return data;
}

const posts = editorial('posts');
const auStarts = editorial('au-starts');
// A ledger row can cover a whole family, or several unrelated fixes can
// affect one processor. Keep the listening notes explicit for each member.
const differences = new Map(effects.map(({ name }) => [name, []]));
const ledger = new Set(
  [...read('../validation/provenance.csv').matchAll(/^([UI]\d+),/gm)].map((match) => match[1])
);
for (const { records, effects: targets, note } of JSON.parse(read('src/data/differences.json'))) {
  assert(targets.length && note.trim(), 'Empty upstream comparison');
  for (const id of records) assert(ledger.has(id), 'Unknown provenance record: ' + id);
  for (const name of targets) {
    const notes = differences.get(name);
    assert(notes, 'Unknown effect in upstream comparisons: ' + name);
    assert(!notes.includes(note), 'Duplicate upstream comparison for ' + name);
    notes.push(note);
  }
}
const plugins = new Set(effects.map((e) => e.plugin));
const catalog = effects.map((effect) => {
  const { name, mono, parent, category, guide } = effect;
  const base = parent ?? (mono ? name.replace(/mono$/i, '') : name);
  const post = posts[name] ?? posts[base];
  const changes = differences.get(name);
  if (parent) assert(changes.length, 'Missing fork comparison: ' + name);
  assert(category && names.has(base), 'Missing category or parent: ' + name);
  for (const mention of guide.match(/\brs[A-Za-z0-9]+\b/g) ?? []) {
    assert(plugins.has(mention), 'Unknown plug-in in ' + name + ' guide: ' + mention);
  }
  if (post) {
    assert(
      new URL(post.url).origin === 'https://www.airwindows.com' && post.title,
      'Check ' + name
    );
  }
  return {
    ...effect,
    post,
    auStart: auStarts[name],
    changes,
    base,
    slug: name.toLowerCase(),
  };
});
catalog.sort((a, b) => a.name.localeCompare(b.name, 'en', { numeric: true }));
mkdirSync('.cache', { recursive: true });
writeFileSync('.cache/catalog.json', JSON.stringify(catalog));
console.log(
  catalog.length,
  'effects,',
  new Set(catalog.map((e) => e.category)).size,
  'categories,',
  Object.keys(posts).length,
  'blog matches'
);
