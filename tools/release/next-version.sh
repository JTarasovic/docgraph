#!/usr/bin/env bash
# Print the next release version, without the leading v, derived from the
# conventional commits since the latest stable tag (decision:derive-release-version).
# git-cliff computes it from the same tag pattern and commit range as the changelog.
# Usage: next-version.sh [repository]
set -euo pipefail
repository=${1:-.}
config="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)/cliff.toml"

latest=$(git -C "$repository" tag --merged HEAD --list 'v*' --sort=-v:refname |
    grep -E '^v[0-9]+\.[0-9]+\.[0-9]+$' | head -n 1 || true)
if [[ -z $latest ]]; then
    echo "next-version: no stable vMAJOR.MINOR.PATCH tag is reachable from HEAD" >&2
    exit 1
fi

next=$(git-cliff --config "$config" --repository "$repository" --offline --bumped-version)
if [[ ! $next =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    echo "next-version: git-cliff proposed an unexpected version: $next" >&2
    exit 1
fi
if [[ $next == "$latest" ]]; then
    echo "next-version: no commits since $latest; there is nothing to release" >&2
    exit 1
fi
echo "${next#v}"
