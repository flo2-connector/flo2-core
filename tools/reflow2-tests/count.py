#!/usr/bin/env python3
"""Count reflow2 0.105.0's server tests that call a tool flo2-core keeps, and hold the sorted list to them.

    python3 tools/reflow2-tests/count.py <a clone of reflow2>

The list is crates/host/tests/reflow2-0.105.0/server-tests.tsv. It must name every such test once and no other: the
script prints the counts, names each test the list lacks or holds too much, and exits 1 when there is one. A test is
counted when its body, or a helper of its own file it calls, calls one of the 76 tools by name. What a line of the list
points to is held to be there by crates/host/tests/reflow2s_tests_are_sorted.rs.
"""

import sys

from reflow2_source import SORTED, Source, kept_tools, tests


def main():
    found = tests(Source(sys.argv[1]))
    kept = kept_tools()
    of_kept = [name for name, _, _, calls in found if calls & kept]
    only_kept = [name for name, _, _, calls in found if calls and calls <= kept]
    print(f"test functions of the server crate: {len(found)}")
    print(f"that call a tool: {sum(1 for test in found if test[3])}")
    print(f"that call a tool flo2-core keeps: {len(of_kept)}")
    print(f"of those, that call no other tool: {len(only_kept)}")
    listed = [
        line.split("\t")[0]
        for line in SORTED.read_text().splitlines()
        if line and not line.startswith("#")
    ]
    lacks = sorted(set(of_kept) - set(listed))
    too_many = sorted(set(listed) - set(of_kept))
    for name in lacks:
        print(f"not in the list: {name}")
    for name in too_many:
        print(f"in the list and not a test that calls a kept tool: {name}")
    if lacks or too_many or len(listed) != len(set(listed)):
        return 1
    print(f"the list names each of the {len(listed)} once")
    return 0


if __name__ == "__main__":
    sys.exit(main())
