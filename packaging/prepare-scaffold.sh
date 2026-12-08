#!/usr/bin/env bash
# Takes the Scaffold's shared data out of the pinned crates (one source, no copy here, not kept in git): the declarations of
# `fs-settings` (`catalog/settings.toml`).
set -euo pipefail
cd "$(dirname "$0")"
meta=$(cargo metadata --format-version 1 --locked)
crate_dir() {
  local manifest
  manifest=$(jq -er --arg n "$1" '[.packages[] | select(.name == $n) | .manifest_path] | if length == 1 then .[0] else error("not exactly one \($n)") end' <<<"$meta")
  dirname "$manifest"
}
settings=$(crate_dir fs-settings)
rm -rf scaffold
mkdir -p scaffold/catalog
cp "$settings/catalog/settings.toml" scaffold/catalog/settings.toml
