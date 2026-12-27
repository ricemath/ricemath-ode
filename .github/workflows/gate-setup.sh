#!/usr/bin/env bash
# Fetch what the offline gate needs from the repository. The tools come from the shared gate image.
set -euo pipefail
cd "$(dirname "$0")/../.."
while IFS= read -r -d '' lock; do
  folder=$(dirname "$lock")
  cargo fetch --locked --manifest-path "$folder/Cargo.toml"
done < <(git ls-files -z '*Cargo.lock')
