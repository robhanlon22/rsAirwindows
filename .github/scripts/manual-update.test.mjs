import assert from 'node:assert/strict';
import test from 'node:test';
import { pending, update } from './manual-update.mjs';

const commit = 'a'.repeat(40);
const release = {
  tag_name: 'v10',
  target_commitish: commit,
  immutable: true,
  prerelease: false,
  draft: false,
};
const current = { tag: 'v10', commit };

test('publish once per release, including new sources with the same template commit', () => {
  assert.deepEqual(update(release, null), current);
  assert.deepEqual(update(release, { tag: 'v9', commit }), current);
  assert.equal(update(release, current), null);
});

test('reject rollback, conflicting versions and malformed markers', () => {
  assert.throws(() => update(release, { tag: 'v11', commit }), /roll back/);
  assert.throws(() => update(release, { tag: 'v10', commit: 'b'.repeat(40) }), /commit changed/);
  assert.throws(() => update(release, { tag: 'v9' }), /Invalid manual/);
  assert.throws(() => update({ ...release, tag_name: 'latest' }, null), /Invalid manual/);
  assert.throws(() => update({ ...release, target_commitish: 'main' }, null), /Invalid manual/);
});

test('reject drafts, prereleases and mutable releases even on first deployment', () => {
  for (const change of [{ draft: true }, { prerelease: true }, { immutable: false }]) {
    assert.throws(() => update({ ...release, ...change }, null), /immutable/);
  }
});

test('only the GitHub API receives the token and only a missing marker bootstraps Pages', async (t) => {
  let marker;
  t.mock.method(globalThis, 'fetch', async (url, options) => {
    assert.equal(options.redirect, 'error');
    if (url === 'https://api.github.com/repos/robhanlon22/rsAirwindowsDocs/releases/latest') {
      assert.equal(options.headers.Authorization, 'Bearer fixture');
      return Response.json(release);
    }
    assert.equal(url, 'https://robhanlon22.github.io/rsAirwindows/manual.json');
    assert.equal(options.headers, undefined);
    return marker;
  });
  marker = new Response(null, { status: 404 });
  assert.deepEqual(await pending('fixture'), current);
  marker = Response.json(current);
  assert.equal(await pending('fixture'), null);
  marker = new Response(null, { status: 503 });
  await assert.rejects(pending('fixture'), /HTTP 503/);
  marker = Response.json(null);
  await assert.rejects(pending('fixture'), /Missing release metadata/);
});
