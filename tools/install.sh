#!/bin/sh
# Puts the flo2-core program on the PATH, where the plugin finds it (detailed design 13, "The plugin files (R9)").
#
#   curl -fsSL https://raw.githubusercontent.com/flo2-connector/flo2-core/main/tools/install.sh | sh
#
# It fetches the release's program for this machine and its sum, and installs the program only when the two agree.
# A release with no sum for the program, or a sum that differs, installs nothing. Machines: Linux and macOS, each on
# x86-64 and ARM. The release's files are named without a version, so the latest is always at the same address:
#
#   flo2-core-linux-x86_64.tar.gz  flo2-core-linux-arm64.tar.gz
#   flo2-core-macos-x86_64.tar.gz  flo2-core-macos-arm64.tar.gz
#   checksums.txt                  one line per file: its sha256, two spaces, its name
#
# Each archive holds the one program, `flo2-core`, at its top.
#
# From a copy on this machine, with no download:
#
#   sh tools/install.sh --from FILE     a program built here (cargo build --release -p host). It is installed as it
#                                       is: nothing was downloaded, so there is no sum to check.
#   sh tools/install.sh --from FOLDER   a folder holding a release's files for this machine (its archive and
#                                       checksums.txt), checked and installed as a download is.
#
# Settings:
#   FLO2_CORE_VERSION   the release's tag (default: the latest release)
#   FLO2_CORE_BIN_DIR   where the program goes (default: ~/.local/bin)
#   FLO2_CORE_REPO      owner/repository on GitHub (default: flo2-connector/flo2-core)
#   FLO2_CORE_STALL     how long a download may stall before it is asked for again, in seconds (default: 30)
#
# A program it replaces is kept beside it as flo2-core.<that program's version>, the last one only, as reflow2's
# installer keeps its own. A session already running keeps the program it started with. Designs are never touched.

set -eu

REPO="${FLO2_CORE_REPO:-flo2-connector/flo2-core}"
BIN_DIR="${FLO2_CORE_BIN_DIR:-$HOME/.local/bin}"
VERSION="${FLO2_CORE_VERSION:-latest}"
# How long a download may stall, in seconds, and how often a file is asked for.
STALL="${FLO2_CORE_STALL:-30}"
TRIES=3
FROM=""

say() { printf '%s\n' "$*"; }
fail() {
  printf 'flo2-core install: %s\n' "$*" >&2
  exit 1
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --from)
      [ "$#" -ge 2 ] || fail "--from needs a program or a folder after it"
      FROM="$2"
      shift 2
      ;;
    --from=*)
      FROM="${1#--from=}"
      shift
      ;;
    -h | --help)
      sed -n '2,30p' "$0" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *) fail "unknown argument: $1 (see --help)" ;;
  esac
done

# ---- this machine -------------------------------------------------------------------------------------------------
os="$(uname -s)"
arch="$(uname -m)"
case "$os/$arch" in
  Linux/x86_64 | Linux/amd64) machine="linux-x86_64" ;;
  # Linux names ARM aarch64; some systems name the same machine arm64.
  Linux/aarch64 | Linux/arm64) machine="linux-arm64" ;;
  Darwin/x86_64) machine="macos-x86_64" ;;
  Darwin/arm64) machine="macos-arm64" ;;
  *) fail "no release is built for $os/$arch. Build from the source instead:
  git clone https://github.com/$REPO && cd flo2-core && cargo build --release -p host
  then: sh tools/install.sh --from target/release/flo2-core" ;;
esac
asset="flo2-core-${machine}.tar.gz"

work="$(mktemp -d)"
trap 'if [ -n "$work" ] && [ -d "$work" ]; then rm -rf "$work"; fi' EXIT
trap 'exit 1' HUP INT PIPE TERM
mkdir "$work/program"

# ---- the program, and its sum checked -----------------------------------------------------------------------------
sha256_of() {
  if command -v sha256sum > /dev/null 2>&1; then
    sha256sum "$1" | awk '{print $1}'
  else
    shasum -a 256 "$1" | awk '{print $1}'
  fi
}

fetch() {
  # $1: a release file's name, written to $work/$1.
  if [ "$VERSION" = "latest" ]; then
    url="https://github.com/$REPO/releases/latest/download/$1"
  else
    url="https://github.com/$REPO/releases/download/$VERSION/$1"
  fi
  command -v curl > /dev/null 2>&1 || fail "curl is not installed, so $url cannot be fetched"
  # A connection not made in 20 seconds, or a transfer under 1,000 bytes a second for $STALL seconds, is given up and
  # asked for again, twice, each time in words. Until 2026-12-29 a transfer that stalled was waited for without end,
  # with nothing said (F-005). Only what may pass is asked again, by curl's exit code: the name not found (6), no
  # connection (7), a transfer cut short (18), out of time (28), a broken connection or an empty answer (35, 52, 56,
  # 92). A file that is not there is not.
  try=1
  while :; do
    code=0
    curl -fsSL --connect-timeout 20 --speed-limit 1000 --speed-time "$STALL" -o "$work/$1" "$url" || code=$?
    case "$code" in
      0) return 0 ;;
      6 | 7 | 18 | 28 | 35 | 52 | 56 | 92) ;;
      *) fail "could not fetch $url; nothing was installed" ;;
    esac
    [ "$try" -lt "$TRIES" ] || fail "could not fetch $url in $TRIES tries; nothing was installed. Run this again later"
    try=$((try + 1))
    say "flo2-core: the download of $1 stopped; trying again ($try of $TRIES)"
    sleep 1
  done
}

checked_and_unpacked() {
  # The archive and checksums.txt are in $work. The archive's line in checksums.txt must name the sum it has.
  expected="$(awk -v name="$asset" '$2 == name || $2 == "*" name {print $1; exit}' "$work/checksums.txt")"
  [ -n "$expected" ] || fail "checksums.txt names no sum for $asset; nothing was installed"
  command -v sha256sum > /dev/null 2>&1 || command -v shasum > /dev/null 2>&1 \
    || fail "neither sha256sum nor shasum is installed, so the sum cannot be checked; nothing was installed"
  actual="$(sha256_of "$work/$asset")"
  [ "$actual" = "$expected" ] || fail "$asset does not have the sum checksums.txt names for it (expected $expected,
it has $actual): it is damaged or not the release's; nothing was installed"
  tar -xzf "$work/$asset" -C "$work/program" flo2-core || fail "$asset holds no program named flo2-core"
}

if [ -z "$FROM" ]; then
  say "flo2-core: fetching $asset ($VERSION) from $REPO"
  fetch "$asset"
  fetch "checksums.txt"
  checked_and_unpacked
  origin="the release $VERSION, its sum checked"
elif [ -d "$FROM" ]; then
  [ -f "$FROM/$asset" ] || fail "$FROM holds no $asset, the release's file for this machine"
  [ -f "$FROM/checksums.txt" ] || fail "$FROM holds no checksums.txt, so the sum of $asset cannot be checked"
  cp "$FROM/$asset" "$FROM/checksums.txt" "$work/"
  checked_and_unpacked
  origin="the release files in $FROM, their sum checked"
elif [ -f "$FROM" ]; then
  cp "$FROM" "$work/program/flo2-core"
  origin="the program $FROM, built on this machine (nothing was downloaded, so there is no sum to check)"
else
  fail "--from names $FROM, which is neither a program nor a folder"
fi
new="$work/program/flo2-core"
chmod 755 "$new"

# A program that cannot run here (another machine's, or one needing a newer system library) says nothing to
# --version: that ends the install before anything is replaced.
new_version="$("$new" --version 2> /dev/null || true)"
case "$new_version" in
  "flo2-core "*) ;;
  *) fail "the program does not run on this machine ('flo2-core --version' answered '$new_version'); nothing was installed" ;;
esac
if [ "$VERSION" != "latest" ] && [ -z "$FROM" ] && [ "flo2-core ${VERSION#v}" != "$new_version" ]; then
  fail "the release $VERSION holds a program that says it is '$new_version'; nothing was installed"
fi

# ---- installed ------------------------------------------------------------------------------------------------------
mkdir -p "$BIN_DIR"
target="$BIN_DIR/flo2-core"
kept=""
if [ -f "$target" ] && [ ! -L "$target" ]; then
  old_version="$("$target" --version 2> /dev/null | awk '{print $NF}' || true)"
  [ -n "$old_version" ] || old_version="unknown"
  if [ "flo2-core $old_version" != "$new_version" ]; then
    for previous in "$BIN_DIR"/flo2-core.[0-9]* "$BIN_DIR"/flo2-core.unknown; do
      if [ -f "$previous" ]; then rm -f "$previous"; fi
    done
    cp -p "$target" "$BIN_DIR/flo2-core.$old_version"
    kept="$BIN_DIR/flo2-core.$old_version"
  fi
fi
# Copied beside, then renamed over: a session running the old program keeps it, and no one sees half a file.
cp "$new" "$BIN_DIR/.flo2-core.new"
chmod 755 "$BIN_DIR/.flo2-core.new"
mv -f "$BIN_DIR/.flo2-core.new" "$target"

installed="$("$target" --version 2> /dev/null || true)"
[ "$installed" = "$new_version" ] || fail "$target did not run once installed"

say "installed: $target ($installed), from $origin"
if [ -n "$kept" ]; then
  say "kept: $kept, the program this replaced (to go back, copy it over $target)"
fi
case ":$PATH:" in
  *":$BIN_DIR:"*) ;;
  *)
    say ""
    say "$BIN_DIR is not on your PATH, and the plugin finds the program there. Add it, for example:"
    say "  export PATH=\"$BIN_DIR:\$PATH\""
    ;;
esac
say ""
say "Your agent starts it as 'flo2-core', in the folder it works in. The design there is ./.flo2/graph, made at the"
say "first write. To connect Claude Code, for every project: claude mcp add --scope user flo2-core -- flo2-core"
say "Every way to set it up: https://github.com/flo2-connector/flo2-core/blob/main/docs/setting-up.md"
say "To install again or update, run this script again."
