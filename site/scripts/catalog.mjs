import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import assert from 'node:assert/strict';
import { fileURLToPath } from 'node:url';

process.chdir(fileURLToPath(new URL('..', import.meta.url)));
const read = (file) => readFileSync(file, 'utf8').replaceAll('\r', '');
const effects = JSON.parse(
  execFileSync(
    'cargo',
    ['run', '--locked', '-q', '-p', 'airwindows-catalog', '--bin', 'export_catalog'],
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
const descriptions = editorial('descriptions');
const guides = editorial('guides');
const technical = editorial('technical');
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
const fold = (text) => text.toLowerCase().replaceAll(/[^a-z0-9]/g, '');
const canonical = new Map(effects.map((e) => [fold(e.name), e.name]));
const index = read('../Airwindopedia.txt').split(/^#{8,}[ \t]+/m, 1)[0];
const categories = new Map();
for (const [, category, list] of index
  .split('# Categories')
  .at(-1)
  .matchAll(/^([A-Za-z -]+): (.*)$/gm)) {
  // Two lists use a period or omit the space after a comma.
  for (const token of list.split(/[,.]/)) {
    const name = canonical.get(fold(token));
    assert(name, 'Unmapped Airwindopedia name: ' + token);
    categories.set(name, category);
  }
}

const additions = {
  Consoles: [
    'ConsoleHChannel',
    'ConsoleHBuss',
    'ConsoleHPre',
    'ConsoleR',
    'ConsoleXChannel',
    'ConsoleXBuss',
    'ConsoleXPre',
    'ConsoleX2Buss',
    'ConsoleX2Channel',
    'ConsoleX2Pre',
    'ConsoleX3',
    'PurestConsole4Channel',
    'PurestConsole4Buss',
  ],
  Biquads: ['BiquadStereo'],
  Reverb: ['Ultralight3'],
  Filter: ['CStrip', 'FastDistance2', 'MidBump'],
  Dynamics: ['Dynamics4', 'Gatelinked'],
  Effects: ['Pafnuty'],
  'Amp Sims': ['PointyDeluxe2', 'PunchyGuitar'],
  Utility: ['SampleUndelay'],
  Saturation: ['Spiral3'],
  'Lo-Fi': ['TapeDustFix'],
  Tape: ['TapeHack3'],
};
for (const [category, list] of Object.entries(additions)) {
  for (const name of list) {
    assert(names.has(name), 'Unknown category assignment: ' + name);
    if (!categories.has(name)) categories.set(name, category);
  }
}
const recommended = new Set();
for (const line of read('../what.txt').split('\n')) {
  const collections = line.match(/\[coll=([^\]]+)\]/)?.[1].split(',');
  if (collections?.includes('Recommended')) {
    const name = canonical.get(fold(line.split(' ')[0]));
    if (name) recommended.add(name);
  }
}

const plugins = new Set(effects.map((e) => e.plugin));
const catalog = effects.map((effect) => {
  const { name, mono, parent } = effect;
  const base = parent ?? (mono ? name.replace(/mono$/i, '') : name);
  const category = categories.get(name) ?? categories.get(base);
  const post = posts[name] ?? posts[base];
  const guide = guides[name] ?? (mono ? guides[base] : null);
  const summary = descriptions[name];
  const signalPath = technical[name];
  const changes = differences.get(name);
  if (parent) assert(changes.length, 'Missing fork comparison: ' + name);
  assert(category && names.has(base), 'Missing category or parent: ' + name);
  assert(summary?.trim(), 'Missing description: ' + name);
  assert(guide?.trim(), 'Missing listening notes: ' + name);
  assert(signalPath?.trim(), 'Missing signal path: ' + name);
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
    category,
    post,
    guide,
    signalPath,
    changes,
    summary,
    base,
    slug: name.toLowerCase(),
    recommended: recommended.has(name),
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
