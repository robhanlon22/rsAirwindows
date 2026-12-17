import { cpSync, existsSync, readFileSync, writeFileSync } from 'node:fs';
import assert from 'node:assert/strict';

const catalog = JSON.parse(readFileSync('.cache/catalog.json', 'utf8'));
for (const { slug, plugin, module, changes, parent } of catalog) {
  const html = readFileSync('dist/plugins/' + slug + '/index.html', 'utf8');
  assert(html.includes(plugin), 'Missing ' + plugin);
  assert.equal(
    html.includes('Differences from ' + (parent ?? 'Airwindows')),
    changes.length > 0,
    'Comparison section does not match the notes for ' + plugin
  );
  for (const note of changes) {
    assert(
      html.includes(note.replaceAll('&', '&amp;').replaceAll('<', '&lt;')),
      'Missing comparison text for ' + plugin
    );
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
  existsSync('../target/doc/airwindows_dsp/index.html') &&
    existsSync('../target/doc/airwindows_catalog/static.CATALOG.html'),
  'Run cargo doc first, as described in site/README.md'
);
cpSync('../target/doc', 'dist/api', { recursive: true });
cpSync('../LICENSE', 'dist/LICENSE.txt');
cpSync('node_modules/@fontsource-variable/inter/LICENSE', 'dist/Inter-LICENSE.txt');
cpSync('node_modules/@lucide/astro/LICENSE', 'dist/Lucide-LICENSE.txt');
writeFileSync(
  'dist/api/index.html',
  '<!doctype html><html lang="en"><meta charset="utf-8"><title>Rust API</title><meta http-equiv="refresh" content="0;url=airwindows_dsp/"><a href="airwindows_dsp/">rsAirwindows DSP library</a></html>'
);
console.log('Verified', catalog.length, 'plug-in pages and bundled the Rust API reference.');
