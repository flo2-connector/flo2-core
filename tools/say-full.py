#!/usr/bin/env python3
"""Copy an export, with each link that does not say how much of a requirement it covers saying that it covers all of it.

reflow2 0.105.0 reads a SATISFIES link with no `coverage` as covering the whole requirement, and flo2-core reads it as not
said (the owner's word of 2026-12-23; docs/interfaces/10, section 8). So on a design with such links the two differ in
what reads delivered, wherever a report says it. On the copy they must not: the compare scripts beside this one, run on
it, find what they found before that day. A link that says `partial` or `planned` is left as it is, and is read as a part
by every report of flo2-core's and by one of reflow2's.

It prints COUNTS ONLY, never a record's id or words: the links, and how many were made to say it.

    python3 -I tools/say-full.py <export.json> <the copy to write>
"""

import json
import sys


def main():
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    with open(sys.argv[1], encoding="utf-8") as f:
        document = json.load(f)
    links = [e for e in document["edges"] if e["edge_type"] == "SATISFIES"]
    silent = [e for e in links if "coverage" not in (e.get("properties") or {})]
    for link in silent:
        link["properties"] = {**(link.get("properties") or {}), "coverage": "full"}
    # The hash is of the document as it was.
    document.pop("content_hash", None)
    with open(sys.argv[2], "w", encoding="utf-8") as f:
        json.dump(document, f, ensure_ascii=False)
    print(json.dumps({"satisfies": len(links), "made_to_say_full": len(silent)}))
    return 0


if __name__ == "__main__":
    sys.exit(main())
