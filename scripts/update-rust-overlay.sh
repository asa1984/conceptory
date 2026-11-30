#!/usr/bin/env bash
# Updates rust-overlay in flake.lock if it does not know the toolchain that rust-toolchain.toml
# names. Renovate updates rust-toolchain.toml as soon as Rust is released, but flake.lock only in its
# lock file maintenance, so the flake would otherwise fail to evaluate until then.
set -euo pipefail

cd "$(dirname "$0")/.."
system=$(nix eval --impure --raw --expr builtins.currentSystem)

# Reading rust-toolchain.toml by its absolute path needs --impure.
toolchain() {
  nix eval --impure --raw ".#legacyPackages.$system.rust-bin" \
    --apply "rust-bin: (rust-bin.fromRustupToolchainFile $PWD/rust-toolchain.toml).drvPath"
}

if toolchain &>/dev/null; then
  exit 0
fi
nix flake update rust-overlay
# Fails with Nix's error if rust-overlay does not know the toolchain yet either.
toolchain >/dev/null
