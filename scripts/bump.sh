#!/usr/bin/env bash
# Bumps the version of roloi everywhere it is stored, then creates a release
# commit and an annotated tag vX.Y.Z.
#
#   package.json, package-lock.json      (npm)
#   src-tauri/Cargo.toml, Cargo.lock     (Rust; Tauri takes its version from here)
#
# Usage: scripts/bump.sh major|minor|patch|X.Y.Z

set -euo pipefail
cd "$(dirname "$0")/.."

die() {
	echo "bump: $*" >&2
	exit 1
}

[[ $# -eq 1 ]] || {
	echo "Usage: $0 major|minor|patch|X.Y.Z" >&2
	exit 2
}

current=$(node -p 'require("./package.json").version')
IFS=. read -r major minor patch <<<"$current"
case "$1" in
major) new="$((major + 1)).0.0" ;;
minor) new="$major.$((minor + 1)).0" ;;
patch) new="$major.$minor.$((patch + 1))" ;;
*) new="$1" ;;
esac

[[ $new =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || die "invalid version '$new', expected X.Y.Z"
[[ $new != "$current" ]] || die "already at $current"
[[ -z $(git status --porcelain) ]] || die "working tree is not clean, commit or stash first"
! git rev-parse -q --verify "refs/tags/v$new" >/dev/null || die "tag v$new already exists"

echo "Bumping $current -> $new"

npm version "$new" --no-git-tag-version >/dev/null
# Only the first `version = ...` line, which is the one in [package].
python3 - "$new" <<'PY'
import re
import sys

path = "src-tauri/Cargo.toml"
with open(path) as f:
    text = f.read()
text = re.sub(r'^version = "[^"]*"', f'version = "{sys.argv[1]}"', text, count=1, flags=re.M)
with open(path, "w") as f:
    f.write(text)
PY
# Let cargo update the version of roloi in Cargo.lock.
(cd src-tauri && cargo metadata --format-version 1 >/dev/null)

git add package.json package-lock.json src-tauri/Cargo.toml src-tauri/Cargo.lock
git commit -q -m "Release v$new"
git tag -a "v$new" -m "roloi v$new"

echo "Created commit and tag v$new. Publish with: git push --follow-tags"
