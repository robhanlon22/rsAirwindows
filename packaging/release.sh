#!/usr/bin/env bash
# Run only in the release job's clean checkout. The tag points to the tested
# commit. The attached archive also includes its generated version metadata.
set -euo pipefail
[[ $(git rev-parse HEAD) == "$GITHUB_SHA" ]]
version=$(python3 packaging/version.py)
tag="v$version"
name="rsAirwindows-$version"
git add -- Cargo.toml Cargo.lock INSTALL.txt
git archive --prefix="$name/" -o "$name.tar.gz" "$(git write-tree)"
{
  echo "Build from \`$name.tar.gz\` for version $version. GitHub’s default source archives contain the unstamped checkout."
  echo
  git log --first-parent --format='- %s (%h)%n%w(0,2,2)%b' "$BEFORE..$GITHUB_SHA"
} > "$RUNNER_TEMP/notes.md"

if [[ ${1:-} != --publish ]]; then
  tar -xzf "$name.tar.gz" -C "$RUNNER_TEMP"
  cargo metadata --locked --format-version 1 --manifest-path "$RUNNER_TEMP/$name/Cargo.toml" >/dev/null
  exit 0
fi

[[ $GITHUB_EVENT_NAME == push && $GITHUB_REF == refs/heads/main ]]
if git show-ref --verify --quiet "refs/tags/$tag"; then
  [[ $(git rev-parse "refs/tags/$tag^{commit}") == "$GITHUB_SHA" ]] || {
    echo "Refusing to reuse $tag for a different commit" >&2
    exit 1
  }
  if [[ $(gh release view "$tag" --json isDraft --jq .isDraft) == false ]]; then
    echo "$tag already published"
    exit 0
  fi
fi

# A late retry must not replace a newer release as Latest.
latest=true
newest=$(git tag --list 'v[0-9]*.0.0' --sort=version:refname | tail -1)
if [[ $newest =~ ^v([0-9]+)\.0\.0$ ]] && (( BASH_REMATCH[1] > ${version%%.*} )); then
  latest=false
fi
gh release create "$tag" "$name.tar.gz" --target "$GITHUB_SHA" \
  --title "rsAirwindows $version" --notes-file "$RUNNER_TEMP/notes.md" --latest="$latest"
