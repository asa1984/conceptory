#!/usr/bin/env bash
# Pushes the packages the overlay adds to the binary cache on R2, and records the paths the cache
# should keep for this revision and system in a manifest (ADR 0021 "Serve the packages conceptory's
# CI builds from a binary cache on Cloudflare R2").
#
# With CHECK_INPUTS=true, also pushes what the flake's checks and packages.ci take to build, such as
# the Rust toolchain and the dependencies that crane builds, so that the checks of pull requests
# build only conceptory's own code (ADR 0025 "Take the inputs of conceptory's checks from the binary
# cache instead of Magic Nix Cache").
#
# Expects aws (the AWS CLI) on PATH and the following environment variables: R2_ENDPOINT (the
# account's S3 API host), R2_BUCKET, AWS_ACCESS_KEY_ID, AWS_SECRET_ACCESS_KEY,
# BINARY_CACHE_SECRET_KEY (the signing key itself), and GITHUB_SHA.
set -euo pipefail

system=$(nix eval --impure --raw --expr builtins.currentSystem)
mapfile -t outputs < <(nix build --no-link --print-out-paths \
  .#conceptory .#ast-grep-rules .#link-ast-grep-rules)
mapfile -t closure < <(nix path-info --recursive "${outputs[@]}")

if [[ ${CHECK_INPUTS:-false} == true ]]; then
  mapfile -t drvs < <(nix eval --raw ".#checks.$system" --apply \
    'checks: builtins.concatStringsSep "\n" (map (check: check.drvPath) (builtins.attrValues checks))')
  drvs+=("$(nix eval --raw .#ci.drvPath)")
  nix build --no-link "${drvs[@]/%/^*}"
  # The derivations' build-time closure with the outputs that the builds above realised, which
  # include those of the derivations they depend on.
  mapfile -t -O "${#closure[@]}" closure < <(
    nix-store --query --requisites --include-outputs "${drvs[@]}" | grep -v '\.drv$'
  )
fi

# cache.nixos.org already serves the paths that come from nixpkgs. The checks' closure has over a
# thousand paths, so look them up in parallel. A failed lookup keeps the path.
# shellcheck disable=SC2016 # The inner sh expands $1.
mapfile -t paths < <(
  printf '%s\n' "${closure[@]}" | sort -u |
    xargs -P 16 -I '{}' sh -c \
      'nix path-info --store https://cache.nixos.org "$1" >/dev/null 2>&1 || printf "%s\n" "$1"' \
      sh '{}' |
    sort
)

key_file=$(mktemp)
trap 'rm -f "$key_file"' EXIT
printf '%s' "$BINARY_CACHE_SECRET_KEY" >"$key_file"

# R2 accepts only its own region names, and the AWS CLI otherwise picks an AWS region.
aws_s3() { aws --endpoint-url "https://$R2_ENDPOINT" --region auto s3 "$@"; }

# Priority 41 makes Nix ask cache.nixos.org (40) first, so lookups of nixpkgs paths do not reach R2.
printf 'StoreDir: /nix/store\nWantMassQuery: 1\nPriority: 41\n' |
  aws_s3 cp - "s3://$R2_BUCKET/nix-cache-info"

# nix copy skips the paths the cache already has and signs the rest as it uploads them.
nix copy \
  --to "s3://$R2_BUCKET?endpoint=$R2_ENDPOINT&region=auto&compression=zstd&secret-key=$key_file" \
  "${paths[@]}"

# The manifest lists every path this revision needs, including those that were already there, so
# garbage collection keeps them.
printf '%s\n' "${paths[@]}" |
  aws_s3 cp - "s3://$R2_BUCKET/manifests/$system/$(date -u +%Y%m%dT%H%M%SZ)-$GITHUB_SHA.txt"
