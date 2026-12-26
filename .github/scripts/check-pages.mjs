// GitHub's Pages uploader omits dotfiles and dot directories. Rustdoc can
// include the build path in its source URLs. Refuse a partial publication.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';

const [root, tag, commit] = process.argv.slice(2);
assert(root && tag && commit, 'Usage: node .github/scripts/check-pages.mjs PUBLIC_DIRECTORY TAG COMMIT');
const marker = JSON.parse(readFileSync(join(root, 'manual.json'), 'utf8'));
assert.deepEqual(marker, { tag, commit }, 'Archive does not match the selected manual release');
const entries = readdirSync(root, { recursive: true, withFileTypes: true });
for (const entry of entries) {
  const path = join(entry.parentPath, entry.name);
  assert(!entry.name.startsWith('.'), 'Pages would omit ' + path);
  assert(entry.isFile() || entry.isDirectory(), 'Unexpected file type: ' + path);
}

for (const page of [
  'index.html',
  'consolidated/index.html',
  'meter/index.html',
  'api/index.html',
  'pagefind/pagefind.js',
]) {
  const file = statSync(join(root, page));
  assert(file.isFile() && file.size > 0, 'Missing or empty ' + page);
}

// Local previews can include unpublished sources. Only release pins may go live.
const sources = JSON.parse(readFileSync(join(root, 'sources.json'), 'utf8'));
for (const key of ['suite', 'consolidated', 'meter']) {
  const pin = sources[key];
  assert(
    Number.isSafeInteger(pin?.build) && pin.build > 0 && /^[0-9a-f]{64}$/.test(pin.sha256),
    'Expected a numbered source and SHA-256 for ' + key
  );
}
console.log('Checked', entries.length, 'entries before Pages upload.');
