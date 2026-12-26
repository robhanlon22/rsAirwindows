// The public site records the exact manual release, even when several
// builds have the same template commit and different product sources.
import assert from 'node:assert/strict';
import { appendFileSync } from 'node:fs';

function number({ tag, commit }) {
  assert(/^v[1-9]\d*$/.test(tag) && /^[0-9a-f]{40}$/.test(commit), 'Invalid manual version');
  const result = Number(tag.slice(1));
  assert(Number.isSafeInteger(result), 'Invalid manual number');
  return result;
}

export function update(release, live) {
  assert(
    release.immutable === true && release.draft === false && release.prerelease === false,
    'Expected a published immutable manual'
  );
  const next = { tag: release.tag_name, commit: release.target_commitish };
  const latest = number(next);
  if (live === null || latest > number(live)) return next;
  assert.equal(next.tag, live.tag, 'Refusing to roll back the live manual');
  assert.equal(next.commit, live.commit, 'Manual release commit changed');
  return null;
}

async function read(url, options, allowMissing = false) {
  const response = await fetch(url, { ...options, redirect: 'error' });
  if (allowMissing && response.status === 404) return null;
  assert(response.ok, url + ': HTTP ' + response.status);
  const data = await response.json();
  assert(data, 'Missing release metadata');
  return data;
}

export async function pending(token) {
  const release = await read(
    'https://api.github.com/repos/robhanlon22/rsAirwindowsDocs/releases/latest',
    { headers: { Authorization: 'Bearer ' + token } }
  );
  // The first deployment has no version marker. A failed request must not
  // be mistaken for a missing marker.
  const live = await read(
    'https://robhanlon22.github.io/rsAirwindows/manual.json',
    { cache: 'no-store' },
    true
  );
  return update(release, live);
}

if (import.meta.main) {
  const next = await pending(process.env.GH_TOKEN);
  if (next) {
    console.log('Checking manual', next.tag, next.commit);
    appendFileSync(process.env.GITHUB_OUTPUT, 'tag=' + next.tag + '\ncommit=' + next.commit + '\n');
  } else {
    console.log('Manual is current.');
  }
}
