#!/usr/bin/env bash
# Builds the container image from a program already built, and pushes nothing.
#
#   docker/build.sh [--program FILE] [IMAGE]
#
#     IMAGE       the image's name, flo2-core:dev unless given
#     --program   the flo2-core to put in it, such as the one in a release's archive. Without it, the program is
#                 built from this checkout, which compiles RocksDB and is slow
#
# The base is ubuntu:22.04, the machine the release's program is built on. A program built on a newer system needs a
# newer C library, and would build an image that ends as it starts. So the program is run on the base first. Where it
# does not run there, an image to try the packaging with is made on a newer base, and says so. FLO2_CORE_DOCKER_BASE
# names the base and allows no other: the release sets it.
#
# Then try the image: docker/smoke.sh IMAGE
set -euo pipefail

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

say() { printf 'docker/build.sh: %s\n' "$*" >&2; }
fail() { say "$*"; exit 1; }

program=""
image=""
while [ "$#" -gt 0 ]; do
  case "$1" in
    --program)
      [ "$#" -ge 2 ] || fail "--program needs a file after it"
      program="$2"
      shift 2
      ;;
    -*) fail "unknown argument: $1 (see the head of this script)" ;;
    *)
      [ -z "$image" ] || fail "one image's name is taken: $image and $1 were given"
      image="$1"
      shift
      ;;
  esac
done
image="${image:-flo2-core:dev}"

if [ -z "$program" ]; then
  say "building the program for release: this compiles RocksDB, and is slow"
  (cd "$repo" && cargo build --release --locked -p host)
  program="${CARGO_TARGET_DIR:-$repo/target}/release/flo2-core"
fi
[ -f "$program" ] || fail "$program is not a program"

# What the recipe reads, and nothing else of the checkout.
staged="$(mktemp -d)"
trap 'if [ -n "$staged" ] && [ -d "$staged" ]; then rm -rf "$staged"; fi' EXIT
cp "$program" "$staged/flo2-core"
cp "$repo/docker/Dockerfile" "$repo/docker/entry.sh" "$staged/"
chmod 755 "$staged/flo2-core" "$staged/entry.sh"

runs_on() {
  docker run --rm --network none --entrypoint /probe/flo2-core -v "$staged:/probe:ro" "$1" --version
}

if [ -n "${FLO2_CORE_DOCKER_BASE:-}" ]; then
  base="$FLO2_CORE_DOCKER_BASE"
  said="$(runs_on "$base")" || fail "the program does not run on $base, the base asked for; no image was built"
else
  base=""
  for candidate in ubuntu:22.04 ubuntu:24.04; do
    if said="$(runs_on "$candidate" 2> /dev/null)"; then
      base="$candidate"
      break
    fi
    say "the program does not run on $candidate"
  done
  [ -n "$base" ] || fail "the program runs on neither base; name one in FLO2_CORE_DOCKER_BASE. No image was built"
  [ "$base" = "ubuntu:22.04" ] \
    || say "the image is made on $base, NOT the release's ubuntu:22.04: it tries the packaging, and is not what a release holds"
fi

docker build --build-arg "BASE=$base" \
  --label "org.opencontainers.image.title=flo2-core" \
  --label "org.opencontainers.image.source=https://github.com/flo2-connector/flo2-core" \
  --label "org.opencontainers.image.version=${said#flo2-core }" \
  --label "org.opencontainers.image.licenses=Apache-2.0" \
  --tag "$image" "$staged"
say "built $image on $base, holding $said; now try it: docker/smoke.sh $image"
