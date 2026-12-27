#!/usr/bin/env bash
# Copies the licence files of the repository root into python/licenses/, where python/pyproject.toml
# (license-files) reads them, so that maturin puts them in the wheel. Stops when a root file is missing.
# Run from anywhere before every "maturin build": the gate and each wheel job call it.
set -euo pipefail
cd "$(dirname "$0")/../.."
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ ! -f "$name" ]; then
    echo "stage_licences: ERROR: $name is missing in the repository root" >&2
    exit 1
  fi
  cp "$name" "python/licenses/$name"
done
