#!/bin/sh
# What release a merge asks for (detailed design 13, "As built", R9): .github/workflows/release.yml asks it, on the release
# pull request and again on the merge, and crates/host/tests/the_release.rs holds it.
#
#   sh tools/release-of.sh version < Cargo.toml
#       The version Cargo.toml gives the workspace.
#
#   sh tools/release-of.sh notes VERSION TITLE < BODY
#       The notes for a person, from the text of the pull request that raised the version to VERSION: what stands under its
#       heading "## Notes for the release", up to the next heading of that level. It fails, saying what to put right, when
#       TITLE is not "Release VERSION" or there are no notes: so a version raised by the way publishes nothing.

set -eu

fail() {
  printf 'flo2-core release: %s\n' "$*" >&2
  exit 1
}

case "${1:-}" in
  version)
    version=$(awk '/^\[/ { in_package = ($0 == "[workspace.package]") }
      in_package && /^version *=/ { gsub(/^version *= *"|".*$/, ""); print; exit }')
    [ -n "$version" ] || fail "Cargo.toml gives the workspace no version"
    printf '%s\n' "$version"
    ;;
  notes)
    [ $# -eq 3 ] || fail "notes takes VERSION and TITLE, and the pull request's text on the input"
    [ "$3" = "Release $2" ] ||
      fail "this raises the version to $2, so its pull request has to be titled 'Release $2'; it is titled '$3'"
    # GitHub ends the lines of a text typed there with a carriage return too. The line an agent signs with is no note.
    notes=$(tr -d '\r' | awk '/^## / { inside = ($0 ~ /^## Notes for the release *$/); next }
      inside && !/Generated with \[Claude Code\]/ { print }')
    printf '%s' "$notes" | grep -q '[^[:space:]]' ||
      fail "the pull request has nothing under a heading '## Notes for the release': say there what is new, and what a person has to do"
    printf '%s\n' "$notes" | sed '/./,$!d'
    ;;
  *) fail "say version or notes" ;;
esac
