#!/usr/bin/env bash
set -euo pipefail
app_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}"
tools_file="$app_root/../../.course-tools/use-course-tools-linux.sh"
if [[ -f "$tools_file" ]]; then source "$tools_file"; fi
cd "$app_root"
mkdir -p storage/app storage/logs
cargo fmt --check
if [[ $# -gt 0 ]]; then cargo test --locked "$@"; exit; fi
cargo check --all-targets --locked
cargo test --locked
