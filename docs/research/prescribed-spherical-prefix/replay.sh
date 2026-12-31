#!/bin/sh
# SPDX-License-Identifier: CC-BY-4.0
set -eu

if [ "$#" -ne 1 ]; then
  printf 'Usage: %s PATH_TO_PINNED_LAKE_PROJECT\n' "$0" >&2
  exit 2
fi

environment_dir=$(CDPATH='' cd -- "$1" && pwd)
package_dir=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)
topic_dir=$(CDPATH='' cd -- "$package_dir/../../.." && pwd)
target_file="$topic_dir/lean/targets/proposition/Target.lean"

verify_digest() {
  expected=$1
  path=$2
  actual=$(LC_ALL=C shasum -a 256 "$path")
  if [ "${actual%% *}" != "$expected" ]; then
    printf 'Digest mismatch: %s\n' "$path" >&2
    exit 2
  fi
}

verify_digest 1bb9bfa56d042f2064d7a53a80f643e9cb1c9104bc1447a26153c267179922ed "$environment_dir/lake-manifest.json"
verify_digest 955328a13ab3502ad02eae34a5944807286d2cf003a6ae4b4930823759a7f39b "$environment_dir/lakefile.toml"
verify_digest ca5f1f601d34c49079e38d7e7041eb0f2a9c227fbc1df0f404820069a052330c "$environment_dir/lean-toolchain"
verify_digest e3a8cd5102af86636d14ac68ae7e7283c48382e013e98b0c02a2ed8492cca76c "$target_file"
verify_digest 3ff1c2348272d3d58d9e044fcefa2500145328f6d815ccb09d743de0512b0112 "$package_dir/extension-candidate.txt"
verify_digest 90e188640deab538a1a506da6b9d934fa639bd10f149181af15e1df6748ee7a2 "$package_dir/degree16-certificate.txt"

output_dir=$(mktemp -d)
trap 'rm -rf "$output_dir"' EXIT
cp "$target_file" "$output_dir/SphereTarget.lean"

lake_env() {
  LEAN_PATH="$output_dir" elan run leanprover/lean4:v4.35.0 lake -d "$environment_dir" env "$@"
}

lake_env lean --version
lake_env lean --trust=0 -j1 -DwarningAsError=true --root="$output_dir" \
  -o "$output_dir/SphereTarget.olean" "$output_dir/SphereTarget.lean"
for module in PrefixContraction FrozenPrefix; do
  lake_env lean --trust=0 -j1 -DwarningAsError=true --root="$package_dir" \
    -o "$output_dir/$module.olean" "$package_dir/$module.lean"
done
lake_env leanchecker -v SphereTarget PrefixContraction FrozenPrefix
rustc --version
rustc --edition 2024 -O -D warnings -C overflow-checks=yes "$package_dir/verify-prefix.rs" -o "$output_dir/verify-prefix"
"$output_dir/verify-prefix" "$package_dir/extension-candidate.txt" "$package_dir/degree16-certificate.txt" > "$output_dir/verification.txt"
cmp "$package_dir/verification.txt" "$output_dir/verification.txt"
cat "$output_dir/verification.txt"
