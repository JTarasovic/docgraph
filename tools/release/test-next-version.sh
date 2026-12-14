#!/usr/bin/env bash
# Rehearse next-version.sh against throwaway commit histories: feat, fix, breaking,
# other-type, prerelease-tag, post-1.0, and empty ranges.
set -euo pipefail
next_version="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/next-version.sh"
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
failures=0

# history <tag> <subject-or-:tag-name>...; prints the repository path.
history() {
    local repository
    repository=$(mktemp -d "$scratch/repository.XXXXXX")
    git init --quiet "$repository"
    git -C "$repository" config user.email rehearsal@example.invalid
    git -C "$repository" config user.name Rehearsal
    # Fixture repositories only: the developer's signing setup must not apply here.
    git -C "$repository" config commit.gpgSign false
    git -C "$repository" config tag.gpgSign false
    git -C "$repository" commit --quiet --allow-empty -m "chore: start"
    git -C "$repository" tag "$1"
    shift
    local entry
    for entry in "$@"; do
        if [[ $entry == :* ]]; then
            git -C "$repository" tag "${entry#:}"
        else
            git -C "$repository" commit --quiet --allow-empty -m "$entry"
        fi
    done
    echo "$repository"
}

expect() {
    local name=$1 expected=$2 repository=$3 actual
    if actual=$(bash "$next_version" "$repository" 2>"$scratch/stderr"); then :; else actual="(refused)"; fi
    if [[ $actual == "$expected" ]]; then
        echo "ok   $name: $actual"
    else
        echo "FAIL $name: expected $expected, got $actual"
        sed 's/^/     /' "$scratch/stderr"
        failures=$((failures + 1))
    fi
}

expect "fix is a patch bump" 0.7.2 "$(history v0.7.1 "fix: repair")"
expect "feat is a minor bump" 0.8.0 "$(history v0.7.1 "fix: repair" "feat: add")"
expect "other types are a patch bump" 0.7.2 "$(history v0.7.1 "chore(deps): update" "ci: tune")"
expect "0.x breaking ! is a minor bump" 0.8.0 "$(history v0.7.1 "feat(cli)!: rename")"
expect "0.x breaking trailer is a minor bump" 0.8.0 \
    "$(history v0.7.1 $'fix: repair\n\nBREAKING CHANGE: removed the old flag')"
expect "prose about breaking changes is not a marker" 0.7.2 \
    "$(history v0.7.1 $'fix: repair\n\nUpstream v5 lists BREAKING CHANGES that do not apply.')"
expect "prerelease tags are not the base" 0.7.2 \
    "$(history v0.7.1 "fix: one" ":v0.8.0-rc.1" "fix: two")"
expect "1.x feat is a minor bump" 1.3.0 "$(history v1.2.3 "feat: add")"
expect "1.x breaking is a major bump" 2.0.0 "$(history v1.2.3 "feat!: remove")"
expect "no commits means nothing to release" "(refused)" "$(history v0.7.1)"

if ((failures > 0)); then
    echo "$failures release-version rehearsal case(s) failed" >&2
    exit 1
fi
