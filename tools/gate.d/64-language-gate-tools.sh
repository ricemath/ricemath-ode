# Language gate scripts: each one stops with status 1 and names its tool when the tool is missing.
# Runs each script with a PATH that holds only bash, dirname and readlink.
bin_dir="$PWD/target/language-gate-tools/bin"
mkdir -p "$bin_dir"
for prog in bash dirname readlink; do
  ln -sf "$(command -v "$prog")" "$bin_dir/$prog"
done

lang_red=0
lang_check() {
  local script="$1" tool="$2" out status
  out="$(PATH="$bin_dir" bash "$PWD/$script" 2>&1)" && status=0 || status=$?
  if [ "$status" -ne 1 ]; then
    echo "error: $script exited with status $status, expected 1" >&2
    lang_red=1
  fi
  if ! printf '%s\n' "$out" | grep -qx "MISSING TOOL: $tool"; then
    echo "error: $script does not print MISSING TOOL: $tool" >&2
    lang_red=1
  fi
}

lang_check kotlin/gate.sh kotlinc
lang_check php/gate.sh php
lang_check swift/gate.sh swift
lang_check vb/gate.sh dotnet

# A skipped check looks like a passed check: none of the four scripts may carry the word.
if grep -n 'S[K]IPPED' kotlin/gate.sh php/gate.sh swift/gate.sh vb/gate.sh >&2; then
  echo "error: a language gate script still has a skipped check" >&2
  lang_red=1
fi

if [ "$lang_red" -ne 0 ]; then
  echo "LANGUAGE GATE TOOLS: RED" >&2
  exit 1
fi
echo "language gate tools: all four scripts stop on a missing tool"
