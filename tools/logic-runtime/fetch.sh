#!/usr/bin/env bash
# Install the pinned, published logic runtime companion for local development.
#
# The archive is checked against its published SHA-256 and its GitHub producer
# attestation, the same evidence the install-runtime action requires in CI. The
# pins are read from install-runtime/action.yml so local and CI runtimes cannot
# drift. Building from source stays available through the logic-runtime-linux and
# logic-runtime-windows tasks, for changes to the runtime recipe itself.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."

repository=JTarasovic/docgraph
pins=install-runtime/action.yml
version=$(sed -n 's/^ *RUNTIME_VERSION: *//p' "$pins")
producer=$(sed -n 's/^ *expected-source-commit: *//p' "$pins")
if [[ -z $version || -z $producer ]]; then
  echo "error: could not read the runtime pins from $pins" >&2
  exit 1
fi

case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) os=linux; extension=tar.gz; executable=docgraph-logic-runtime ;;
  MINGW*-x86_64 | MSYS*-x86_64) os=windows; extension=zip; executable=docgraph-logic-runtime.exe ;;
  *) echo "error: docgraph supports Linux and Windows x86_64 hosts" >&2; exit 1 ;;
esac

# Must match DOCGRAPH_LOGIC_RUNTIME in mise.toml.
destination=target/logic-runtime/$os-x86_64
stamp=$destination/companion-version
# Source builds write build-inputs.sha256, and a fetch replaces the whole directory,
# so that file means the last runtime written here was built from source. Keep it.
if [[ -f $destination/$executable && -f $destination/build-inputs.sha256 ]]; then
  echo "keeping the source-built logic runtime in $destination; delete it to fetch $version"
  exit 0
fi
if [[ -f $destination/$executable && -f $stamp && $(<"$stamp") == "$version" ]]; then
  echo "logic runtime $version is already installed in $destination"
  exit 0
fi

if ! command -v gh >/dev/null 2>&1; then
  echo "error: the GitHub CLI (gh) is required to download and verify the runtime" >&2
  exit 1
fi

tag=logic-runtime-$os-$version
payload=docgraph-logic-runtime-$os-x86_64-$version
asset=$payload.$extension
work=target/logic-runtime/.fetch
rm -rf "$work"
mkdir -p "$work/extract"
trap 'rm -rf "$work"' EXIT

echo "downloading $asset"
gh release download "$tag" --repo "$repository" --dir "$work" \
  --pattern "$asset" --pattern "$asset.sha256"
(cd "$work" && sha256sum --check --strict --quiet "$asset.sha256")
for subject in "$asset" "$asset.sha256"; do
  gh attestation verify "$work/$subject" --repo "$repository" \
    --signer-workflow "$repository/.github/workflows/logic-runtime.yml" \
    --source-digest "$producer" --source-ref refs/heads/main \
    --deny-self-hosted-runners >/dev/null
done

if [[ $os == windows ]]; then
  # Git Bash's GNU tar reads D:\... as host:path and cannot read zip archives;
  # Windows' own bsdtar handles both.
  "$(cygpath -u "$SYSTEMROOT")/System32/tar.exe" -xf "$(cygpath -w "$work/$asset")" \
    -C "$(cygpath -w "$work/extract")"
else
  tar -xzf "$work/$asset" -C "$work/extract"
fi
test -f "$work/extract/$payload/$executable"
test -d "$work/extract/$payload/licenses"

printf '%s\n' "$version" > "$work/extract/$payload/companion-version"
rm -rf "$destination"
mv "$work/extract/$payload" "$destination"
echo "installed logic runtime $version in $destination"
