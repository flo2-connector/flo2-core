#!/bin/sh
# Makes the release files that tools/install.sh fetches (detailed design 13, "As built", R9). The files' names are
# written here once: .github/workflows/release.yml packs and sums with this script, and
# crates/host/tests/the_plugin.rs makes a release's files with it and installs them with install.sh.
#
#   sh tools/pack-release.sh names
#       The four archives' names, one per line.
#
#   sh tools/pack-release.sh archive PROGRAM FOLDER [--machine MACHINE] [--version VERSION] [--fast]
#       Packs PROGRAM as FOLDER/flo2-core-<machine>.tar.gz, holding the one program `flo2-core` at its top, where
#       the machine is this one. The program must run here and answer --version as 'flo2-core <its version>'.
#         --machine   the machine the archive is meant for (linux-x86_64, linux-arm64, macos-x86_64, macos-arm64);
#                     packing fails when this machine is another
#         --version   the version the program must say it is, such as a tag's without its v; packing fails when
#                     it says another
#         --fast      gzip's fastest level, for a test's program, which is over 500 MB (the default is level 9)
#
#   sh tools/pack-release.sh sums FOLDER [--all]
#       Writes FOLDER/checksums.txt, one line per archive in FOLDER: its sha256, two spaces, its name.
#         --all       fails unless all four archives are in FOLDER

set -eu

MACHINES="linux-x86_64 linux-arm64 macos-x86_64 macos-arm64"

fail() {
  printf 'flo2-core pack-release: %s\n' "$*" >&2
  exit 1
}

name_of() { printf 'flo2-core-%s.tar.gz' "$1"; }

this_machine() {
  # As tools/install.sh names it.
  case "$(uname -s)/$(uname -m)" in
    Linux/x86_64 | Linux/amd64) echo "linux-x86_64" ;;
    Linux/aarch64 | Linux/arm64) echo "linux-arm64" ;;
    Darwin/x86_64) echo "macos-x86_64" ;;
    Darwin/arm64) echo "macos-arm64" ;;
    *) fail "no release is named for $(uname -s)/$(uname -m)" ;;
  esac
}

sha256_of() {
  if command -v sha256sum > /dev/null 2>&1; then
    sha256sum "$1" | awk '{print $1}'
  elif command -v shasum > /dev/null 2>&1; then
    shasum -a 256 "$1" | awk '{print $1}'
  else
    fail "neither sha256sum nor shasum is installed"
  fi
}

archive() {
  [ "$#" -ge 2 ] || fail "archive needs a program and a folder (see the head of this script)"
  program="$1"
  folder="$2"
  shift 2
  machine=""
  version=""
  level="-9"
  while [ "$#" -gt 0 ]; do
    case "$1" in
      --machine)
        [ "$#" -ge 2 ] || fail "--machine needs a machine after it"
        machine="$2"
        shift 2
        ;;
      --version)
        [ "$#" -ge 2 ] || fail "--version needs a version after it"
        version="$2"
        shift 2
        ;;
      --fast)
        level="-1"
        shift
        ;;
      *) fail "unknown argument to archive: $1" ;;
    esac
  done

  here="$(this_machine)"
  if [ -n "$machine" ] && [ "$machine" != "$here" ]; then
    fail "the archive is meant for $machine, and this machine is $here"
  fi
  [ -f "$program" ] || fail "$program is not a program"

  # The program must run here, and say the version it is released as.
  said="$("$program" --version 2> /dev/null || true)"
  case "$said" in
    "flo2-core "?*) ;;
    *) fail "the program does not run here ('flo2-core --version' answered '$said')" ;;
  esac
  if [ -n "$version" ] && [ "$said" != "flo2-core $version" ]; then
    fail "the program says it is '$said', and the release is $version"
  fi

  asset="$(name_of "$here")"
  work="$(mktemp -d)"
  trap 'if [ -n "$work" ] && [ -d "$work" ]; then rm -rf "$work"; fi' EXIT
  trap 'exit 1' HUP INT PIPE TERM
  cp "$program" "$work/flo2-core"
  chmod 755 "$work/flo2-core"
  # No macOS resource files beside the program (._flo2-core), and no name or time of the packing in the gzip header.
  COPYFILE_DISABLE=1 tar -C "$work" -cf "$work/flo2-core.tar" flo2-core
  gzip -n "$level" -c "$work/flo2-core.tar" > "$work/$asset"
  held="$(tar -tzf "$work/$asset")"
  [ "$held" = "flo2-core" ] || fail "$asset holds '$held', not the one program flo2-core"
  mkdir -p "$folder"
  mv -f "$work/$asset" "$folder/$asset"
  printf 'packed: %s (%s)\n' "$folder/$asset" "$said"
}

sums() {
  [ "$#" -ge 1 ] || fail "sums needs a folder (see the head of this script)"
  folder="$1"
  shift
  all=""
  while [ "$#" -gt 0 ]; do
    case "$1" in
      --all)
        all=1
        shift
        ;;
      *) fail "unknown argument to sums: $1" ;;
    esac
  done
  [ -d "$folder" ] || fail "$folder is not a folder"

  lines=""
  count=0
  for machine in $MACHINES; do
    asset="$(name_of "$machine")"
    if [ -f "$folder/$asset" ]; then
      lines="$lines$(sha256_of "$folder/$asset")  $asset
"
      count=$((count + 1))
    elif [ -n "$all" ]; then
      fail "$folder holds no $asset"
    fi
  done
  [ "$count" -gt 0 ] || fail "$folder holds no archive of a release"
  printf '%s' "$lines" > "$folder/checksums.txt.new"
  mv -f "$folder/checksums.txt.new" "$folder/checksums.txt"
  cat "$folder/checksums.txt"
}

[ "$#" -ge 1 ] || fail "say names, archive or sums (see the head of this script)"
what="$1"
shift
case "$what" in
  names) for machine in $MACHINES; do name_of "$machine" && echo; done ;;
  archive) archive "$@" ;;
  sums) sums "$@" ;;
  *) fail "unknown: $what (say names, archive or sums)" ;;
esac
