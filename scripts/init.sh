#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."
if ! command -v uvx >/dev/null; then
	printf 'Install uv before running setup.\n' >&2
	exit 1
fi
hk_version="$(sed -n 's/^min_hk_version = "\([^"]*\)"$/\1/p' hk.pkl)"
: "${hk_version:?missing min_hk_version in hk.pkl}"

# Base dependencies
cargo install cargo-binstall

# Other dependencies
cargo binstall "hk@$hk_version" cargo-dist cargo-release git-cliff

hk validate --deny-warnings
hk install
