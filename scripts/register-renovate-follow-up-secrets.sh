#!/usr/bin/env bash
# Copies the credentials of the GitHub App swampman from the 1Password vault conceptory-ci to the
# secret and variable the workflow renovate-follow-up reads. 1Password holds the values, so run this
# again after changing them there. Run it signed in to 1Password with the op CLI and to GitHub with
# gh.
#
# | GitHub                            | 1Password (vault conceptory-ci) |
# | --------------------------------- | ------------------------------- |
# | secret SWAMPMAN_PRIVATE_KEY (env) | swampman/private-key.pem        |
# | variable SWAMPMAN_CLIENT_ID (env) | swampman/username               |
#
# (env) means the environment renovate-follow-up, which must exist already.
#
# Values pass only through pipes, never through command arguments or files.
set -euo pipefail

repo=asa1984/conceptory
environment=renovate-follow-up
vault=conceptory-ci

# Reads the value before calling gh, so a failed read never sets an empty value.
read_item() { op read --no-newline "op://$vault/$1"; }

secret() {
  local value
  value=$(read_item "$2")
  printf '%s' "$value" | gh secret set "$1" --repo "$repo" --env "$environment"
}

variable() {
  local value
  value=$(read_item "$2")
  printf '%s' "$value" | gh variable set "$1" --repo "$repo" --env "$environment"
}

secret SWAMPMAN_PRIVATE_KEY swampman/private-key.pem
variable SWAMPMAN_CLIENT_ID swampman/username
