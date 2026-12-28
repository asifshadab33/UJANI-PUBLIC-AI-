#!/usr/bin/env bash
# Report exact reverse dependency paths for known Public AI RustSec lockfile findings.
# Diagnostic only: this script does not suppress advisories or claim remediation.
set -euo pipefail

manifest="apps/desktop/src-tauri/Cargo.toml"
lockfile="apps/desktop/src-tauri/Cargo.lock"

if [[ ! -f "$manifest" || ! -f "$lockfile" ]]; then
  echo "Missing desktop Cargo manifest or lockfile." >&2
  exit 2
fi

# Match cargo-audit's broad lockfile scope as closely as Cargo's resolved graph allows.
# If a locked package is absent from the graph, distinguish it from a package absent
# from Cargo.lock. Optional/target-specific packages are not called remediated.
graph="$(cargo tree --manifest-path "$manifest" --locked --all-features --target all --prefix none)"

packages=(
  "keyring@3.6.3"
  "dbus-secret-service@4.2.0"
  "secret-service@4.0.0"
  "zbus@4.4.0"
  "glib@0.18.5"
  "proc-macro-error@1.0.4"
  "ttf-parser@0.25.1"
  "zbus_names@3.0.0"
  "zvariant@4.2.0"
  "zvariant_derive@4.2.0"
  "chrono@0.4.45"
  "pin-project-lite@0.2.18"
)

for package in "${packages[@]}"; do
  name="${package%@*}"
  version="${package#*@}"
  echo "::group::Reverse dependency evidence: ${package}"

  if grep -Fqx "${name} v${version}" <<< "$graph"; then
    cargo tree \
      --manifest-path "$manifest" \
      --locked \
      --all-features \
      --target all \
      --invert "$package"
  else
    locked="$(python3 -c '
import sys, tomllib
data = tomllib.loads(sys.stdin.read())
name, version = sys.argv[1:3]
print("yes" if any(
    item.get("name") == name and item.get("version") == version
    for item in data.get("package", [])
) else "no")
' "$name" "$version" < "$lockfile")"

    if [[ "$locked" == "yes" ]]; then
      echo "$package remains in Cargo.lock but is not activated in the all-features/all-targets graph; it may be optional, target-specific, or stale lockfile residue. This is not a remediation claim."
    else
      echo "$package is absent from the desktop Cargo.lock."
    fi
  fi

  echo "::endgroup::"
done
