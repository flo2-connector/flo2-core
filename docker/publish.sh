#!/usr/bin/env bash
# Puts one image name for both machines into a registry, from the images each machine built and tried.
#
#   docker/publish.sh --to NAME --version VERSION [--latest] ARCHIVE ARCHIVE
#
#     NAME        the image's name with its registry, such as ghcr.io/flo2-connector/flo2-core
#     --version   the version, which is the tag, and what the image in each archive says it is
#     --latest    also give it the tag `latest`: for a release that is no pre-release
#     ARCHIVE     what `docker save IMAGE | gzip` wrote, one for amd64 and one for arm64
#
# Each is pushed as NAME:VERSION-<machine>, then NAME:VERSION is made of the two, so `docker pull NAME:VERSION` gives
# each computer its own. It ends by reading it back: both machines have to be there. The last line it prints is
# NAME@<digest>, which names this image for good, where a tag can be moved.
#
# It logs in nowhere: whoever runs it has done so. The release runs it (.github/workflows/release.yml), and tries it
# before that on a registry of its own, on every pull request that touches it.
set -euo pipefail

say() { printf 'docker/publish.sh: %s\n' "$*" >&2; }
fail() { say "$*"; exit 1; }

name="" version="" latest="" archives=()
while [ "$#" -gt 0 ]; do
  case "$1" in
    --to) name="${2:?--to needs a name after it}"; shift 2 ;;
    --version) version="${2:?--version needs a version after it}"; shift 2 ;;
    --latest) latest=yes; shift ;;
    -*) fail "unknown argument: $1 (see the head of this script)" ;;
    *) archives+=("$1"); shift ;;
  esac
done
[ -n "$name" ] && [ -n "$version" ] || fail "--to and --version are needed"
[ "${#archives[@]}" -eq 2 ] || fail "two archives are needed, one for each machine; ${#archives[@]} given"

# All is looked at before anything is pushed.
declare -A held=()
for archive in "${archives[@]}"; do
  loaded="$(docker load --input "$archive" | sed -n 's/^Loaded image: //p')"
  [ -n "$loaded" ] || fail "$archive holds no image with a name"
  machine="$(docker image inspect "$loaded" --format '{{.Architecture}}')"
  said="$(docker image inspect "$loaded" --format '{{index .Config.Labels "org.opencontainers.image.version"}}')"
  [ "$said" = "$version" ] || fail "$archive holds version '$said', and $version is to be published; nothing was pushed"
  case "$machine" in amd64 | arm64) ;; *) fail "$archive is for $machine; nothing was pushed" ;; esac
  [ -z "${held[$machine]:-}" ] || fail "both archives are for $machine; nothing was pushed"
  # Both archives may hold the same name, and loading the second takes it from the first.
  docker tag "$loaded" "$name:$version-$machine"
  held[$machine]="$name:$version-$machine"
done

for machine in amd64 arm64; do
  docker push --quiet "${held[$machine]}" >&2
done
tags=(--tag "$name:$version")
if [ -n "$latest" ]; then tags+=(--tag "$name:latest"); fi
docker buildx imagetools create "${tags[@]}" "${held[amd64]}" "${held[arm64]}" >&2

for tag in "$version" ${latest:+latest}; do
  there="$(docker buildx imagetools inspect "$name:$tag" --raw)"
  for machine in amd64 arm64; do
    grep -Eq "\"architecture\": *\"$machine\"" <<< "$there" || fail "$name:$tag is there without $machine"
  done
done
digest="$(docker buildx imagetools inspect "$name:$version" --format '{{.Manifest.Digest}}')"
[ -n "$digest" ] || fail "$name:$version does not say its digest"
say "published $name:$version, for amd64 and arm64${latest:+, and as latest}"
printf '%s@%s\n' "$name" "$digest"
