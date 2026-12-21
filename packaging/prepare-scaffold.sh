#!/usr/bin/env bash
# Takes the Scaffold's shared data out of the pinned crates (one source, no copy here, not kept in git): the declarations of
# `fs-settings` (`catalog/settings.toml`) and the style descriptors of `fs-components-styles` (`themes/styles/`, as they are).
set -euo pipefail
cd "$(dirname "$0")"
meta=$(cargo metadata --format-version 1 --locked)
crate_dir() {
  local manifest
  manifest=$(jq -er --arg n "$1" '[.packages[] | select(.name == $n) | .manifest_path] | if length == 1 then .[0] else error("not exactly one \($n)") end' <<<"$meta")
  # Git-bash on Windows: cargo prints `D:\a\...`; turn it into a path bash understands (no-op where cygpath does not exist).
  if command -v cygpath >/dev/null; then manifest=$(cygpath -u "$manifest"); fi
  dirname "$manifest"
}
settings=$(crate_dir fs-settings)
styles=$(crate_dir fs-components-styles)
rm -rf scaffold themes
mkdir -p scaffold/catalog themes
cp "$settings/catalog/settings.toml" scaffold/catalog/settings.toml
cp -R "$styles/themes/styles" themes/styles
