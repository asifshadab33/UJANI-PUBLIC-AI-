#!/usr/bin/env bash
# Emit reproducible reverse dependency paths for every currently tracked
# desktop RustSec warning. This is evidence collection, not an advisory waiver.
set -euo pipefail

manifest="apps/desktop/src-tauri/Cargo.toml"
if [[ ! -f "$manifest" ]]; then
  echo "Missing desktop Cargo manifest: $manifest" >&2
  exit 2
fi

# Keep versions aligned with docs/DEPENDENCY-TRIAGE.md and issue #73.
# --target all includes platform-specific dependency edges; excluding dev
# dependencies keeps this report focused on build/runtime exposure.
packages=(
  "glib@0.18.5"
  "chrono@0.4.45"
  "proc-macro-error@1.0.4"
  "ttf-parser@0.25.1"
  "zbus_names@3.0.0"
  "zvariant@4.2.0"
  "zvariant_derive@4.2.0"
  "pin-project-lite@0.2.18"
)

for package in "${packages[@]}"; do
  printf '\n===== Reverse dependency path: %s =====\n' "$package"
  cargo tree \
    --manifest-path "$manifest" \
    --locked \
    --target all \
    --edges normal,build,features \
    --invert "$package"
done
