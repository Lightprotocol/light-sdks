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

# Return 0 if crate $1 at version $2 is already on crates.io, by reading the
# sparse index (https://doc.rust-lang.org/cargo/reference/registry-index.html).
published_on_crates_io() {
  local name="$1" version="$2" path
  case "${#name}" in
    1) path="1/$name" ;;
    2) path="2/$name" ;;
    3) path="3/${name:0:1}/$name" ;;
    *) path="${name:0:2}/${name:2:2}/$name" ;;
  esac
  curl -sf -A "light-sdks-publish" "https://index.crates.io/$path" \
    | jq -e --arg v "$version" 'select(.vers == $v)' >/dev/null 2>&1
}

# Collect publishable workspace members (publish field absent => publishable;
# `publish = false` shows up as an empty array in cargo metadata) and drop the
# ones whose current version is already on crates.io, so a single-crate bump
# publishes only that crate.
# Note: avoid `mapfile` (bash 4+) so this runs on macOS's default bash 3.2.
PKGS=()
SKIPPED=()
while IFS=$'\t' read -r name version; do
  if published_on_crates_io "$name" "$version"; then
    SKIPPED+=("$name@$version")
  else
    PKGS+=("$name@$version")
  fi
done < <(
  cargo metadata --no-deps --format-version 1 \
    | jq -r '.packages[] | select(.publish == null) | "\(.name)\t\(.version)"' \
    | sort
)

if [ "${#SKIPPED[@]}" -gt 0 ]; then
  echo "Already on crates.io, skipping (${#SKIPPED[@]}):"
  printf '  %s\n' "${SKIPPED[@]}"
  echo ""
fi

if [ "${#PKGS[@]}" -eq 0 ]; then
  echo "Nothing to publish: every workspace crate version is already on crates.io."
  exit 0
fi

PKG_ARGS=()
for pkg in "${PKGS[@]}"; do
  PKG_ARGS+=(-p "${pkg%@*}")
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
