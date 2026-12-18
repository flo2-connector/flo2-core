#!/usr/bin/env python3
"""Set flo2-core's regions beside reflow2 0.105.0's `detect_gaps` with `scope`, on the same design files.

For each export file given: flo2-core's `regions` example imports it and, for every Project and Component, works out
the region `detect_gaps` reads at the depth given and the open findings in it; reflow2 0.105.0 imports it into a
design held in memory and answers `detect_gaps` with that `scope` and `depth`, with room for everything. The two are
compared seed by seed: the region's size, and the findings in the region, by id and in order, kept to the names
flo2-core's checks can raise, and how many of those are about the whole design.

It prints COUNTS ONLY, never a record's id or words, so it can be run on real designs: for each file, the first 12
hex digits of its SHA-256, how many seeds were compared, how many agree on the region's size, how many agree on the
findings in it, and whether any check was not computed. It exits 1 when any seed differs.

flo2-core's side is the example's own reading, not the tool's reply, so the fields flo2-core adds to the reply of
`detect_gaps` (the list `fields` of crates/tools/tests/shared/added.json) are not compared here. The script reads
that list and holds that reflow2's reply has none of them, as the tests do.

    python3 -I tools/compare-regions.py <reflow2-mcp 0.105.0> <flo2-core's regions example> <depth> <export.json>...

Build the example first: `cargo build --release -p tools --example regions`; it is
`target/release/examples/regions`.
"""

import hashlib
import json
import os
import subprocess
import sys
import tempfile

ROOM = 100_000_000


def added_to(tool):
    """The top fields flo2-core adds to the reply of `tool`, from the one place they are kept: the list `fields` of
    crates/tools/tests/shared/added.json, which the tests read too."""
    kept = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "crates", "tools", "tests", "shared",
                        "added.json")
    with open(kept, encoding="utf-8") as f:
        return [row["field"] for row in json.load(f)["fields"] if row["tool"] == tool]


class Reflow2:
    """reflow2 0.105.0 over stdio, on a design held in memory, in a folder of its own that is removed after."""

    def __init__(self, binary, path):
        self.home = tempfile.TemporaryDirectory(prefix="r2-")
        self.p = subprocess.Popen(
            [binary, "--ephemeral"],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            text=True,
            bufsize=1,
            env={**os.environ, "RUST_LOG": "warn", "HOME": self.home.name},
        )
        self.n = 0
        self.rpc("initialize", {"protocolVersion": "2025-06-18", "capabilities": {},
                                "clientInfo": {"name": "compare-regions", "version": "0"}})
        self.rpc("notifications/initialized", {}, notify=True)
        self.call("import_graph", {"path": os.path.abspath(path)})

    def rpc(self, method, params=None, notify=False):
        m = {"jsonrpc": "2.0", "method": method}
        if params is not None:
            m["params"] = params
        if not notify:
            self.n += 1
            m["id"] = self.n
        self.p.stdin.write(json.dumps(m) + "\n")
        self.p.stdin.flush()
        return None if notify else json.loads(self.p.stdout.readline())

    def call(self, name, args):
        r = self.rpc("tools/call", {"name": name, "arguments": args})
        if "error" in r or r["result"].get("isError"):
            raise SystemExit(f"reflow2 refused {name}; nothing more is printed about it")
        res = r["result"]
        return res.get("structuredContent") or json.loads(res["content"][0]["text"])

    def close(self):
        self.p.stdin.close()
        self.p.wait(timeout=60)
        self.home.cleanup()


def main():
    if len(sys.argv) < 5:
        print(__doc__)
        return 2
    binary, example, depth, files = sys.argv[1], sys.argv[2], int(sys.argv[3]), sys.argv[4:]
    differs = False
    added = added_to("detect_gaps")
    for path in files:
        digest = hashlib.sha256(open(path, "rb").read()).hexdigest()[:12]
        ours = json.loads(subprocess.run([example, path, str(depth)], check=True, capture_output=True,
                                         text=True).stdout)
        names = set(ours["names_raised"])
        r2 = Reflow2(binary, path)
        size_same = findings_same = 0
        for s in ours["seeds"]:
            theirs = r2.call("detect_gaps", {"scope": s["seed"], "depth": depth, "budget_chars": ROOM})
            assert theirs["budget"]["detail"] == "full" and theirs["budget"]["listed"] == theirs["in_scope"]
            assert not [k for k in added if k in theirs], "reflow2's reply holds a field flo2-core adds"
            items = [i for i in theirs["items"] if i["gap_source"] in names]
            size_same += theirs["region_size"] == s["region_size"]
            project_level = sum(1 for i in items if i["scope"] == "project")
            findings_same += ([i["id"] for i in items] == s["in_scope"] and project_level == s["project_level"])
        r2.close()
        n = len(ours["seeds"])
        ok = size_same == n and findings_same == n and not ours["not_computed"]
        differs |= not ok
        print(json.dumps({
            "file": digest,
            "seeds": n,
            "region_size_equal": size_same,
            "findings_in_region_equal": findings_same,
            "not_computed": len(ours["not_computed"]),
            "match": ok,
        }))
    return 1 if differs else 0


if __name__ == "__main__":
    sys.exit(main())
