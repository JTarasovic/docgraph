#!/usr/bin/env bash
# Fail when a Linux binary needs a newer glibc than docgraph supports.
#
# The floor is glibc 2.38: aws-lc, under reqwest's rustls, calls sscanf and strtol
# with _GNU_SOURCE, which glibc 2.38's headers bind to __isoc23_ symbols. Ubuntu
# 24.04, Debian 13, RHEL 10 and later meet it. A binary needs the
# highest GLIBC_ version it references without the WEAK flag; a weak reference,
# such as Rust std's optional pidfd_spawnp, still loads on an older glibc.
set -euo pipefail

floor=${GLIBC_FLOOR:-2.38}
(($# > 0)) || {
    echo "usage: $0 BINARY..." >&2
    exit 2
}

status=0
for binary in "$@"; do
    required=$(
        readelf --version-info --wide "$binary" |
            awk '/Name: GLIBC_[0-9.]+/ && /Flags: none/ {
                for (i = 1; i < NF; i++) if ($i == "Name:") { sub(/^GLIBC_/, "", $(i + 1)); print $(i + 1) }
            }' |
            sort -V |
            tail -n 1
    )
    if [[ -z $required ]]; then
        echo "$binary: no glibc version requirement found" >&2
        status=1
    elif [[ $(printf '%s\n%s\n' "$required" "$floor" | sort -V | tail -n 1) != "$floor" ]]; then
        echo "$binary: needs glibc $required, above the supported floor $floor:" >&2
        # Column 5 is the binding; weak symbols do not set the floor.
        readelf --dyn-syms --wide "$binary" |
            awk '$5 != "WEAK"' |
            grep -oE '[^ ]+@GLIBC_[0-9.]+' |
            sort -u |
            while IFS= read -r symbol; do
                version=${symbol##*@GLIBC_}
                if [[ $(printf '%s\n%s\n' "$version" "$floor" | sort -V | tail -n 1) != "$floor" ]]; then
                    echo "  $symbol" >&2
                fi
            done
        status=1
    else
        echo "$binary: needs glibc $required (floor $floor)"
    fi
done
exit "$status"
