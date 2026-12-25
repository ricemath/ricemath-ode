#!/usr/bin/env bash
# Provision the runner before the offline gate.
set -euo pipefail
cd "$(dirname "$0")/../.."
sudo apt-get update
sudo apt-get install -y qemu-user gcc-aarch64-linux-gnu libc6-dev-arm64-cross build-essential clang-tidy cppcheck gcc-mingw-w64-x86-64 \
  libffi-platypus-perl octave-dev libperl-critic-perl libtest2-suite-perl \
  octave perltidy wine wine64 python3-venv gnucobol
rustup target add aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages \
  ruff==0.17.6 pytest==9.2.0 miss_hit==0.9.44 maturin==1.16.0
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
npm install --prefix "$JS_TOOLS" --no-save --package-lock=false \
  eslint@9.39.1 prettier@3.6.2 typescript-eslint@8.48.1 @types/node@22.19.1 \
  typescript@5.9.3
# Fetch independent crates as well as the root workspace. Keep build output out.
while IFS= read -r -d '' lock; do
  cargo fetch --locked --manifest-path "${lock%Cargo.lock}Cargo.toml"
done < <(find . -type d \( -name .git -o -name target -o -name node_modules \) -prune \
  -o -type f -name Cargo.lock -print0)
