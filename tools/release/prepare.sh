#!/usr/bin/env bash
# Run cargo-release preparation at the derived release version, or at an explicit
# override. Without --execute it is cargo-release's non-mutating preview.
# Usage: prepare.sh [--execute] [VERSION]
# The mise task passes its usage values as usage_execute and usage_version, because
# its Windows command cannot build an argument list conditionally.
set -euo pipefail
execute=${usage_execute:-false}
override=${usage_version:-}
for argument in "$@"; do
    case $argument in
        --execute) execute=true ;;
        -*) echo "prepare: unknown option $argument" >&2; exit 2 ;;
        *) override=$argument ;;
    esac
done

derived=$(bash "$(dirname "${BASH_SOURCE[0]}")/next-version.sh")
if [[ -z $override ]]; then
    version=$derived
    echo "release version: $version (derived from commits)"
elif [[ ! $override =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    echo "prepare: the override must be a numeric MAJOR.MINOR.PATCH version: $override" >&2
    exit 2
else
    version=$override
    if [[ $version == "$derived" ]]; then
        echo "release version: $version (override matches the derived version)"
    else
        echo "release version: $version (override; derived version is $derived)"
    fi
fi

arguments=(release "$version" --workspace)
if [[ $execute == true ]]; then
    arguments+=(--execute)
fi
cargo "${arguments[@]}"
