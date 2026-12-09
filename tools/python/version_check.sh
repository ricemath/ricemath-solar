#!/usr/bin/env bash
# Fails when `version` in python/pyproject.toml differs from `version` in the root Cargo.toml.
set -euo pipefail
cd "$(dirname "$0")/../.."
crate_version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "${1:-Cargo.toml}" | head -n 1)
py_version=$(sed -n 's/^version = "\(.*\)"$/\1/p' "${2:-python/pyproject.toml}" | head -n 1)
if [ -z "$crate_version" ] || [ "$crate_version" != "$py_version" ]; then
  echo "version check: python/pyproject.toml has '$py_version', Cargo.toml has '$crate_version'" >&2
  exit 1
fi
