import { cpSync, existsSync, readFileSync, writeFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import { ELEMENT_NODE, parse, walkSync } from 'ultrahtml';

const escapeText = (text) =>
  text.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;');
const catalog = JSON.parse(readFileSync('.cache/catalog.json', 'utf8'));
const presetBlobs = new Set();
function checkPreset(path, subtype) {
  const xml = readFileSync('dist/' + path, 'utf8');
  assert.equal(
    Number(xml.match(/<key>subtype<\/key>\s*<integer>(\d+)<\/integer>/)?.[1]),
    subtype,
    path
  );
  assert(!presetBlobs.has(xml), 'Duplicate preset ' + path);
  presetBlobs.add(xml);
}
for (const {
  slug,
  name,
  plugin,
  id,
  module,
  signalPath,
  article,
  changes,
  parent,
  auStart,
  auSubtype,
  auv3Subtype,
  console: desk,
} of catalog) {
  const html = readFileSync('dist/plugins/' + slug + '/index.html', 'utf8');
  assert(html.includes(plugin), 'Missing ' + plugin);
  assert(
    html.includes('CLAP / VST3') && html.includes('cargo xtask package all ' + plugin),
    'Missing native formats or build command for ' + plugin
  );
  assert.equal(
    html.includes('Differences from ' + (parent ?? 'Airwindows')),
    changes.length > 0,
    'Comparison section does not match the notes for ' + plugin
  );
  assert(html.includes(escapeText(signalPath)), 'Missing signal path for ' + plugin);
  assert(
    html.includes(id) && html.includes('rsAirwindows.Consolidated'),
    'Check both plug-in identities for ' + name
  );
  assert(html.includes('href="/rsAirwindows/start/#lv2">LV2</a>'), slug);
  assert(html.includes('href="/rsAirwindows/rack/">Patch ' + plugin + ' in VCV Rack</a>'), slug);
  assert(html.includes('cargo run --locked --release -p rs-consolidated-app -- --effect ' + name));
  assert.equal(
    html.includes('id="airwindopedia"'),
    Boolean(article),
    'Check original notes for ' + name
  );
  assert.equal(
    html.includes('consolidated/screens/' + name + '.png'),
    desk,
    'Check desk image for ' + name
  );
  const preset = 'presets/' + plugin + '.aupreset';
  assert.equal(html.includes(preset), Boolean(auStart), 'Check the AU preset link for ' + plugin);
  if (auStart) {
    assert(html.includes(escapeText(auStart)), 'Missing AU settings for ' + plugin);
    for (const [path, subtype] of [
      [preset, auSubtype],
      ['presets/auv3/' + plugin + '-AUv3.aupreset', auv3Subtype],
      ['consolidated/' + preset, Buffer.from('Z3OG').readUInt32BE()],
      [
        'consolidated/presets/auv3/' + plugin + '-AUv3.aupreset',
        Buffer.from('Z3O3').readUInt32BE(),
      ],
    ]) {
      assert(html.includes('href="/rsAirwindows/' + path + '"'), 'Missing preset ' + path);
      checkPreset(path, subtype);
    }
  }
  for (const note of changes) {
    assert(html.includes(escapeText(note)), 'Missing comparison text for ' + plugin);
  }
  const source = 'plugins/' + module + '/src/lib.rs';
  assert(
    existsSync('../' + source) && html.includes('/blob/main/' + source),
    'Missing Rust source link for ' + plugin
  );
  assert(
    html.includes('data-pagefind-body') && html.includes('data-slug="' + slug + '"'),
    'Missing search metadata for ' + plugin
  );
}
assert(existsSync('dist/pagefind/pagefind.js'));
assert(
  existsSync('../target/doc/airwindows_manual/struct.Entry.html') &&
    existsSync('../target/doc/airwindows_dsp/index.html') &&
    existsSync('../target/doc/airwindows_catalog/static.CATALOG.html'),
  'Run cargo doc first, as described in site/README.md'
);
cpSync('../target/doc', 'dist/api', { recursive: true });
cpSync('../LICENSE', 'dist/LICENSE.txt');
cpSync('../manual/LICENSE', 'dist/consolidated/LICENSE.txt');
cpSync('node_modules/@fontsource-variable/inter/LICENSE', 'dist/Inter-LICENSE.txt');
cpSync('node_modules/@lucide/astro/LICENSE', 'dist/Lucide-LICENSE.txt');
writeFileSync(
  'dist/api/index.html',
  '<!doctype html><html lang="en"><meta charset="utf-8"><title>Rust API</title><meta http-equiv="refresh" content="0;url=airwindows_dsp/"><a href="airwindows_dsp/">rsAirwindows DSP library</a></html>'
);
console.log('Verified', catalog.length, 'plug-in pages and bundled the Rust API reference.');

// Check the HTML that Pages will serve, including links into the Rust reference.
// Reading every generated effect page also catches a moved public asset or slug.
const root = new URL('/rsAirwindows/', 'https://robhanlon22.github.io');
const files = [
  'index.html',
  '404.html',
  'start/index.html',
  'rack/index.html',
  'developers/index.html',
  'changelog/index.html',
  'consolidated/index.html',
  'consolidated/start/index.html',
  'consolidated/developers/index.html',
  'consolidated/rack/index.html',
  'meter/index.html',
  'meter/start/index.html',
  'meter/rack/index.html',
  'meter/developers/index.html',
  ...catalog.map(({ slug }) => 'plugins/' + slug + '/index.html'),
];
// Inspect actual elements, including external script sources. Text embedded
// in a script or style is not part of the page's links or visible prose.
const pages = new Map();
// In the response HTML, the links must work before any script runs. The
// disclosure precedes its links so Tab enters the expanded list.
function checkNavigation(path, controls) {
  const { menu, nav, theme } = controls;
  assert(menu && nav && theme, 'Missing manual header in ' + path);
  assert('hidden' in menu.attributes && 'hidden' in theme.attributes, 'Inert button in ' + path);
  assert.equal(menu.attributes['aria-controls'], nav.attributes.id);
  assert(menu.loc[0].start < nav.loc[0].start, 'Menu follows its links in ' + path);
  assert(!('hidden' in nav.attributes), 'Navigation needs scripts in ' + path);
  const links = nav.children.filter((node) => node.name === 'a');
  const product = path.match(/^dist\/(meter\/|consolidated\/)/)?.[1] ?? '';
  const base = root.pathname + product;
  assert.equal(links.length, 5, 'Incomplete navigation in ' + path);
  for (const suffix of ['', 'start/', 'developers/']) {
    assert(
      links.some((a) => a.attributes.href === base + suffix),
      'Missing ' + suffix + ' in ' + path
    );
  }
}

function inspect(path) {
  if (pages.has(path)) return pages.get(path);
  const html = readFileSync(path, 'utf8');
  const links = [];
  const anchors = new Set();
  const controls = {};
  walkSync(parse(html), (node) => {
    if (node.type !== ELEMENT_NODE) return;
    const { id, src, href } = node.attributes;
    if (id) {
      assert(!anchors.has(id), 'Repeated ID ' + id + ' in ' + path);
      anchors.add(id);
      if (id === 'nav' || id === 'menu' || id === 'theme') controls[id] = node;
    }
    if (node.attributes['data-alternate']) links.push(node.attributes['data-alternate']);
    if (src) links.push(src);
    if (href) links.push(href);
    if (node.name !== 'p' && node.name !== 'li') return;
    // A newline across an inline Astro tag can remove the only space between words.
    const paragraph = html.slice(node.loc[0].end, node.loc[1].start);
    const glued = paragraph.match(
      /.{0,16}(?:[\p{L}\d]<(?:a |strong>|code>|em>)|<\/(?:a|strong|code|em)>[\p{L}\d]).{0,32}/u
    );
    assert(!glued, 'Check spacing in ' + path + ' near ' + glued?.[0]);
  });
  if (!path.startsWith('dist/api/')) checkNavigation(path, controls);
  if (path.endsWith('/start/index.html')) {
    assert(
      links.some((href) => href.endsWith('/releases/latest')),
      'Missing source release in ' + path
    );
    assert(
      !links.some(
        (href) => href.includes('/actions/workflows/') || href.includes('/actions/runs/')
      ),
      'Use source builds in the setup guide ' + path
    );
  }
  const info = { anchors, links };
  pages.set(path, info);
  return info;
}

let checked = 0;
for (const file of files) {
  const page = new URL(file, root);
  for (const attr of inspect('dist/' + file).links) {
    const link = new URL(attr.replaceAll('&amp;', '&'), page);
    if (link.origin !== root.origin || !link.pathname.startsWith(root.pathname)) continue;
    let target = 'dist/' + decodeURIComponent(link.pathname.slice(root.pathname.length));
    if (target.endsWith('/')) target += 'index.html';
    assert(existsSync(target), file + ' links to missing ' + target);
    if (link.hash && target.endsWith('.html')) {
      assert(
        inspect(target).anchors.has(decodeURIComponent(link.hash.slice(1))),
        file + ' has a broken anchor ' + attr
      );
    }
    checked++;
  }
}
console.log('Checked', checked, 'internal links across', files.length, 'manual pages.');
