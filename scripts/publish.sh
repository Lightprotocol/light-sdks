#!/usr/bin/env bash
set -euo pipefail

# Publish all publishable workspace crates to crates.io.
#
# Usage:
#   scripts/publish.sh              # dry-run (default, no upload)
#   scripts/publish.sh --execute    # actually publish to crates.io
#
# Prerequisites for --execute:
#   - A crates.io token: `cargo login` (or set CARGO_REGISTRY_TOKEN)
#
# Notes:
#   - Crates are published in one `cargo publish` invocation; cargo (1.90+)
#     resolves the dependency order between interdependent workspace members.
#   - --no-verify is used because interdependent crates can't be verified
#     against crates.io until their dependencies are uploaded in the same run.

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

EXECUTE=false
if [ "${1:-}" = "--execute" ]; then
  EXECUTE=true
elif [ -n "${1:-}" ]; then
  echo "Unknown argument: $1" >&2
  echo "Usage: $0 [--execute]" >&2
  exit 1
fi

# Collect publishable workspace members (publish field absent => publishable;
# `publish = false` shows up as an empty array in cargo metadata).
# Note: avoid `mapfile` (bash 4+) so this runs on macOS's default bash 3.2.
PKGS=()
while IFS= read -r line; do
  PKGS+=("$line")
done < <(
  cargo metadata --no-deps --format-version 1 \
    | jq -r '.packages[] | select(.publish == null) | .name' \
    | sort
)

if [ "${#PKGS[@]}" -eq 0 ]; then
  echo "No publishable workspace crates found." >&2
  exit 1
fi

PKG_ARGS=()
for pkg in "${PKGS[@]}"; do
  PKG_ARGS+=(-p "$pkg")
done

echo "========================================="
echo "Workspace crates to publish (${#PKGS[@]}):"
printf '  %s\n' "${PKGS[@]}"
echo "========================================="
echo ""

# Always compile-check first.
echo "Running compile check (cargo build --workspace)..."
cargo build --workspace
echo ""

if [ "$EXECUTE" = true ]; then
  echo "Publishing to crates.io..."
  read -p "Proceed with publishing ${#PKGS[@]} crates to crates.io? (y/N) " -n 1 -r
  echo
  if [[ ! $REPLY =~ ^[Yy]$ ]]; then
    echo "Cancelled."
    exit 0
  fi
  cargo publish "${PKG_ARGS[@]}" --no-verify --allow-dirty
  echo ""
  echo "All crates published."
else
  echo "Dry-run (no upload). Pass --execute to publish."
  cargo publish "${PKG_ARGS[@]}" --dry-run --no-verify --allow-dirty
  echo ""
  echo "Dry-run complete."
fi
