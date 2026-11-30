#!/usr/bin/env bash
# Packs the calendar names of the languages in `dates.toml` into `packaging/dates/<tag>/names.blob` (CLDR through ICU4X, the packer `fs-release pack-texts` at a
# pinned commit; the same bytes on every machine). Not kept in git (generated, like the icon). `FS_RELEASE_BIN`: an already built packer (local use).
set -euo pipefail
cd "$(dirname "$0")"
REV=704cdb32ff2e5f35c6c253e409797a8d2581f6e9
locales=$(sed -n 's/^locales *= *\[\(.*\)\].*/\1/p' dates.toml | tr -d '" ')
[ -n "$locales" ] || { echo "dates.toml: no locales" >&2; exit 1; }
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
packer=${FS_RELEASE_BIN:-}
if [ -z "$packer" ]; then
  cargo install --git https://github.com/FreeSynergy-Net/fs-release --rev "$REV" --locked --root "$work/bin" fs-release
  packer=$work/bin/bin/fs-release
fi
"$packer" pack-texts --sources ../crates/fs-starter/texts --out "$work/out" --locales "$locales"
rm -rf dates
for tag in ${locales//,/ }; do
  mkdir -p "dates/$tag"
  cp "$work/out/dates/$tag/names.blob" "dates/$tag/names.blob"
done
