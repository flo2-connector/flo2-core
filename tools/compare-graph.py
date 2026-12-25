#!/usr/bin/env python3
"""Set flo2-core's `graph_report` beside reflow2 0.105.0's, on the same design files.

For each export file given: flo2-core's `graph` example imports it and prints three answers (the report with every
check and every increment, the report as given by default, and the report as a document); reflow2 0.105.0 imports it
into a design held in memory and answers the same three calls, with the same room. Each answer is compared whole,
after what flo2-core says otherwise is applied to reflow2's, each a named difference (interface 10, section 8): the
blocks of the server's own (`served_by`, `behind_record`, `export_standing`) are left out of both, the sentences
pointing to a tool flo2-core does not keep are left out, and the findings' words are said as `compare-findings.py`
and `compare-defects.py` say them (every list is read from the one file that keeps them). The document cuts
each top gap to 20 and 40 words; flo2-core cuts its own words, so reflow2's section is written again from its own
`top_gaps`, said as here and then cut (`top_gaps_cut` counts the documents where that moved a cut, `again`, and where
this script could not find the section it writes in reflow2's document, `not_found`).

On a design that holds steps of reasoning, the owner's rules of 2026-12-23 and 24 read some of it otherwise than reflow2
(what counts as delivered, what an accepted decision has withdrawn, a claim more than 64 steps above its ground;
docs/differences-from-reflow2.md): an answer that differs there is counted as `reasoning`, apart, with the fields it differs in. An answer that
differs in nothing but the last digits of `allocation.modularity` is counted as `modularity_last_digit`, apart:
reflow2's own number differs there between its own calls on one design. Every other difference counts.

flo2-core adds a field of its own to `graph_report`'s reply in its JSON form, on a design that holds an open
increment (interface 10, section 11). The fields it adds to a tool's reply are read from the one place they are kept,
the list `fields` of crates/tools/tests/shared/added.json, and taken off the top of each answer of flo2-core's before
it is compared; reflow2 gives none of them. The example asks the tool itself, so on such a design the field is there
to take off. The document holds none of it.

A design with a file that only its author is linked to differs in how many defects it has, since flo2-core finds that
such a file serves nothing (the owner's word of 2026-12-23): `compare-defects.py` counts those files, as explained.

A design with links that do not say how much of a requirement they cover differs in what reads delivered, since flo2-core
reads such a link as not said (the owner's word of 2026-12-23): run this on the copy `say-full.py` makes of it, where
nothing may differ for that.

It prints COUNTS ONLY, never a record's id or words, so it can be run on real designs: for each file, the first 12 hex
digits of its SHA-256 and, for each answer, whether it matched or differed, with the names of the fields that differ
(reflow2's field names, never the design's). It exits 1 when any answer differs on a design with no reasoning.

    python3 -I tools/compare-graph.py <reflow2-mcp 0.105.0> <flo2-core's graph example> <export.json>...

Build the example first: `cargo build --release -p tools --example graph`; it is `target/release/examples/graph`.
"""

import collections
import hashlib
import json
import os
import subprocess
import sys
import tempfile


def said_otherwise(*lists):
    """reflow2's words that flo2-core says otherwise, from the one place they are kept, in the order given: the named
    lists of crates/tools/tests/shared/said_otherwise.json, which the tests read too."""
    kept = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "crates", "tools", "tests", "shared",
                        "said_otherwise.json")
    with open(kept, encoding="utf-8") as f:
        held = json.load(f)["lists"]
    return [(pair["theirs"], pair["ours"]) for name in lists for pair in held[name]["pairs"]]


SAID_OTHERWISE = said_otherwise("findings", "parks_held", "graph_report", "the program calls itself flo2-core")

OWN_BLOCKS = ["served_by", "behind_record", "export_standing"]


def added_to(tool):
    """The top fields flo2-core adds to the reply of `tool`, from the one place they are kept: the list `fields` of
    crates/tools/tests/shared/added.json, which the tests read too."""
    kept = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "crates", "tools", "tests", "shared",
                        "added.json")
    with open(kept, encoding="utf-8") as f:
        return [row["field"] for row in json.load(f)["fields"] if row["tool"] == tool]


def without_added(reply, added):
    """flo2-core's reply with the fields it adds taken off the top: what is left is what reflow2 answers."""
    if isinstance(reply, dict):
        return {k: v for k, v in reply.items() if k not in added}
    return reply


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
                                "clientInfo": {"name": "compare-graph", "version": "0"}})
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
            raise SystemExit(f"reflow2 refused {name}")
        res = r["result"]
        if res.get("structuredContent") is not None:
            return res["structuredContent"]
        text = res["content"][0]["text"]
        try:
            return json.loads(text)
        except ValueError:
            return {"text": text}

    def close(self):
        self.p.stdin.close()
        self.p.wait(timeout=60)
        self.home.cleanup()


def said_as_here(v):
    if isinstance(v, str):
        for theirs, ours in SAID_OTHERWISE:
            v = v.replace(theirs, ours)
        return v
    if isinstance(v, dict):
        return {k: said_as_here(x) for k, x in v.items()}
    if isinstance(v, list):
        return [said_as_here(x) for x in v]
    return v


def common(v):
    v = json.loads(json.dumps(v))
    for k in OWN_BLOCKS:
        v.pop(k, None)
    return v


def differing(a, b):
    return sorted(k for k in set(a) | set(b) if a.get(k) != b.get(k))


def only_modularity_last_digit(a, b):
    """Whether two reports differ in nothing but the last digits of `allocation.modularity`.

    reflow2 0.105.0's own modularity differs in its last digit between its own calls on one design (measured
    2026-12-14 on one real design: two values in 18 calls, apart in the sixteenth digit; flo2-core gave one of the
    two in 8 of 8). Such an answer is counted apart, never as a match and never as a difference.
    """
    if differing(a, b) != ["allocation"]:
        return False
    x, y = dict(a["allocation"] or {}), dict(b["allocation"] or {})
    m, n = x.pop("modularity", None), y.pop("modularity", None)
    if x != y or not isinstance(m, float) or not isinstance(n, float):
        return False
    return abs(m - n) <= 1e-12 * max(abs(m), abs(n), 1.0)


GAP_TITLE_WORDS, GAP_PROSE_WORDS = 20, 40


def clamp_words(text, most):
    words = text.split()
    if len(words) <= most:
        return text, False
    return " ".join(words[:most]) + " \u2026", True


def top_gaps_section(top_gaps, truncated):
    """The document's section on the top gaps, as both programs write it from the report's `top_gaps`."""
    out, cut = "## Top gaps (look here first)\n\n", 0
    for g in top_gaps:
        title, t_cut = clamp_words(g["title"], GAP_TITLE_WORDS)
        description, d_cut = clamp_words(g["description"], GAP_PROSE_WORDS)
        cut += t_cut or d_cut
        out += f"- **[{g['severity']:.2f}]** {title} \u2014 {description}\n"
    if truncated:
        out += f"- _\u2026and {truncated} more._\n"
    if cut:
        out += (f"\n_{cut} gap(s) above are CUT SHORT \u2014 titles at {GAP_TITLE_WORDS} words, prose at "
                f"{GAP_PROSE_WORDS}. `detect_gaps` carries the full text._\n")
    return out + "\n"


def document_as_here(text, report):
    """reflow2's document as flo2-core gives it, and whether its top gaps were cut again.

    Each top gap is cut to 20 and 40 words. flo2-core cuts its own words, so where a finding's words are said
    otherwise the cut falls at another word: the section is written again from reflow2's own `top_gaps`, said as
    here and then cut, in place of the section reflow2 cut before its words were said as here. It is written again
    only where this script's writing of the section from reflow2's own words is, to the character, the section in
    reflow2's document.
    """
    gaps = report.get("top_gaps") or []
    theirs = top_gaps_section(gaps, report.get("gaps_truncated", 0)) if gaps else ""
    if not theirs or text.count(theirs) != 1:
        return said_as_here(text), "none" if not gaps else "not_found"
    before, after = text.split(theirs)
    here = top_gaps_section(said_as_here(gaps), report.get("gaps_truncated", 0))
    return said_as_here(before) + here + said_as_here(after), "again" if here != said_as_here(theirs) else "same"


def sections_differing(a, b):
    """For each heading of the document (reflow2's fixed words), how many of its lines differ."""
    def split(text):
        out, at = collections.OrderedDict(), "(before the first heading)"
        for line in text.split("\n"):
            if line.startswith("#"):
                at = line
            out.setdefault(at, []).append(line)
        return out
    x, y = split(a), split(b)
    counts = {}
    for h in list(x) + [h for h in y if h not in x]:
        la, lb = x.get(h, []), y.get(h, [])
        n = sum(1 for p, q in zip(la, lb) if p != q) + abs(len(la) - len(lb))
        if n:
            counts[h] = n
    return counts


def main():
    if len(sys.argv) < 4:
        print(__doc__)
        return 2
    binary, example, files = sys.argv[1], sys.argv[2], sys.argv[3:]
    differs = False
    for path in files:
        digest = hashlib.sha256(open(path, "rb").read()).hexdigest()[:12]
        ours = json.loads(subprocess.run([example, path], check=True, capture_output=True, text=True).stdout)
        room = ours["room"]
        added = added_to("graph_report")
        reasoning = ours["steps_of_reasoning"] > 0
        try:
            r2 = Reflow2(binary, path)
            pairs = [
                ("every", ours["every"], r2.call("graph_report", {"include_verifications": True,
                                                                  "include_open_increments": True,
                                                                  "budget_chars": room})),
                ("default", ours["default"], r2.call("graph_report", {"budget_chars": room})),
                ("document", ours["document"], r2.call("graph_report", {"format": "markdown"})),
            ]
            r2.close()
        except SystemExit as e:
            print(json.dumps({"file": digest, "reflow2": str(e)}))
            differs = True
            continue
        counts = collections.Counter()
        fields = collections.Counter()
        not_computed = 0
        recut = collections.Counter()
        sections = collections.Counter()
        for label, o, t in pairs:
            not_computed += len(o.get("not_computed", []))
            if label == "document":
                text, how = document_as_here(t.get("text", ""), pairs[1][2])
                recut[how] += 1
                a, b = common(o), {"text": text}
                if a != b and not reasoning:
                    sections.update(sections_differing(a.get("text", ""), text))
            else:
                a, b = common(without_added(o, added)), common(said_as_here(t))
            if a == b:
                counts["match"] += 1
                continue
            if label != "document" and only_modularity_last_digit(a, b):
                counts["modularity_last_digit"] += 1
                continue
            counts["reasoning" if reasoning else "differ"] += 1
            fields.update(f"{label}.{k}" for k in differing(a, b))
        ok = counts["differ"] == 0 and not_computed == 0
        differs |= not ok
        print(json.dumps({
            "file": digest,
            "answers": len(pairs),
            "steps_of_reasoning": ours["steps_of_reasoning"],
            "not_computed": not_computed,
            "counts": dict(sorted(counts.items())),
            "fields_differing": dict(sorted(fields.items())),
            "top_gaps_cut": dict(sorted(recut.items())),
            "document_sections_differing": dict(sorted(sections.items())),
            "ok": ok,
        }))
    return 1 if differs else 0


if __name__ == "__main__":
    sys.exit(main())
