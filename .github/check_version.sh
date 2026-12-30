#!/usr/bin/env bash
# Fail unless the Cargo.toml version is newer than every released v*.*.* tag.
set -euo pipefail

version=$(cargo metadata --locked --no-deps --format-version 1 | grep -o '"version":"[^"]*"' | head -n 1 | cut -d '"' -f 4)

if [[ ! "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "::error::Version '$version' is not MAJOR.MINOR.PATCH."
  exit 1
fi

tags=$(git ls-remote --tags --refs origin 'v*')
latest=$(sed -n 's|.*refs/tags/v\([0-9]*\.[0-9]*\.[0-9]*\)$|\1|p' <<< "$tags" | sort -V | tail -n 1)

if [[ -n "$latest" ]]; then
  newest=$(printf '%s\n%s\n' "$latest" "$version" | sort -V | tail -n 1)
  if [[ "$version" == "$latest" || "$newest" != "$version" ]]; then
    echo "::error::Version $version must be newer than the released $latest. Update Cargo.toml and Cargo.lock."
    exit 1
  fi
fi

echo "Version $version is unreleased (latest release: ${latest:-none})."
