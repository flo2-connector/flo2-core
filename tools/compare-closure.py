#!/usr/bin/env python3
"""Set flo2-core's `closure_report` and `arrival_delta` beside reflow2 0.105.0's, on the same design files.

For each export file given: flo2-core's `closure` example imports it and prints its closure report, its arrival
delta for every increment and every release the design holds, and its two refusals (an id that names nothing, and a
record that is neither an increment nor a release); reflow2 0.105.0 imports the file into a design held in memory and
answers the same calls. Each answer is compared whole, after what flo2-core says otherwise is applied to reflow2's,
each a named difference (interface 10, section 8): the findings' words are said as `compare-findings.py` and
`compare-defects.py` say them, the arrival note that points to `set_capability_delivery`, which is not kept,
names `create_node` with the field, and the reason a path budget cannot be judged names `depends_on` as the
`draw_edges` item it is here.

With `--criterion`, reflow2 first declares a closure criterion on the design it imported (all five legs at 60 per
cent, with `set_closure_criterion`, on the design's first project or on one made for it) and exports it again, and
both programs answer on that export: a design that
declares none gets no verdict, so without this the verdicts and the first hole are compared on few designs. That
export is reflow2's, so it holds none of the fields flo2-core adds to `export_graph`'s reply (the list `fields` of
crates/tools/tests/shared/added.json): the script stops if it ever holds one, since the file would then carry a field
of flo2-core's.

On a design that holds steps of reasoning, the owner's rules of 2026-12-23 and 24 read some of it otherwise than reflow2
(what counts as delivered, what an accepted decision has withdrawn, a claim more than 64 steps above its ground;
docs/differences-from-reflow2.md): an answer that differs there is counted as `reasoning`, apart.

reflow2 reads an id that begins with the id of a design this one pins, then a colon, as a call aimed at that other
design, whether or not this design holds a record under that id, and refuses it when the pin names a server and no
export file. flo2-core does not carry that routing (detailed design 12) and answers on the record the design holds:
such an answer is counted as `aimed_at_a_pin`, apart. Every other difference counts.

A design with links that do not say how much of a requirement they cover differs in what reads delivered, since flo2-core
reads such a link as not said (the owner's word of 2026-12-23): run this on the copy `say-full.py` makes of it, where
nothing may differ for that.

It prints COUNTS ONLY, never a record's id or words, so it can be run on real designs: for each file, the first 12 hex
digits of its SHA-256, how many answers matched or differed, and the names of the fields that differ (reflow2's field
names, never the design's). It exits 1 when any answer differs on a design with no reasoning.

    python3 -I tools/compare-closure.py [--criterion] <reflow2-mcp 0.105.0> <flo2-core's closure example> <export.json>...

Build the example first: `cargo build --release -p tools --example closure`; it is `target/release/examples/closure`.
"""

import collections
import hashlib
import importlib.util
import json
import os
import re
import subprocess
import sys
import tempfile


def lists_of(name):
    """Another compare script beside this one."""
    here = os.path.dirname(os.path.abspath(__file__))
    sys.dont_write_bytecode = True  # leave no cache folder beside the scripts
    spec = importlib.util.spec_from_file_location(name.replace("-", "_"), os.path.join(here, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


GRAPH = lists_of("compare-graph")

SAID_OTHERWISE = GRAPH.said_otherwise("findings", "parks_held", "closure_report", "the program calls itself flo2-core")

LEGS = ["traceability", "budgets", "seams", "decisions", "provenance"]
THRESHOLD = 60.0
NAMES_NOTHING = "epoch:names-nothing-compare-closure"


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


def ask(r2, name, args):
    """reflow2's answer to one call: its reply, or `{"refused": its words}`."""
    r = r2.rpc("tools/call", {"name": name, "arguments": args})
    if "error" in r:
        return {"refused": r["error"]["message"]}
    res = r["result"]
    if res.get("isError"):
        return {"refused": res["content"][0]["text"]}
    if res.get("structuredContent") is not None:
        return res["structuredContent"]
    return json.loads(res["content"][0]["text"])


def same_refusal(ours, theirs):
    """Whether two refusals say the same: reflow2's words may be wrapped by the protocol's own."""
    a, b = ours.get("refused"), theirs.get("refused")
    return isinstance(a, str) and isinstance(b, str) and (a == b or a in b)


AIMED_AT_A_PIN = re.compile(r"REFUSED, and nothing ran: `arrival_delta` was aimed at design (\S+) \(")


def aimed_at_a_pin(target, ours, theirs):
    """Whether reflow2 refused `target` as a call aimed at the pinned design its id begins with, and flo2-core answered.

    reflow2 0.105.0 routes on the id's prefix alone (`service/tracked.rs`), so a record this design holds under such
    an id cannot be read there; flo2-core does not carry the routing and answers on the record.
    """
    m = AIMED_AT_A_PIN.search(theirs.get("refused") or "")
    return m is not None and target.startswith(m.group(1) + ":") and "refused" not in ours


def differing(a, b):
    return sorted(k for k in set(a) | set(b) if a.get(k) != b.get(k))


def main():
    args = sys.argv[1:]
    criterion = "--criterion" in args
    args = [a for a in args if a != "--criterion"]
    if len(args) < 3:
        print(__doc__)
        return 2
    reflow2, example, files = args[0], args[1], args[2:]
    differs = False
    for path in files:
        with open(path, "rb") as f:
            digest = hashlib.sha256(f.read()).hexdigest()[:12]
        work = tempfile.TemporaryDirectory(prefix="cc-")
        try:
            r2 = GRAPH.Reflow2(reflow2, path)
            asked = path
            if criterion:
                held = ask(r2, "scan_nodes", {"node_type": "Project", "brief": True}).get("items") or []
                project = min((p["node_id"] for p in held), default=None)
                if project is None:
                    project = "proj:compare-closure"
                    ask(r2, "create_nodes", {"nodes": [{"node_type": "Project", "id": project,
                                                         "props": {"name": "Compared", "description": "Compared."}}]})
                made = ask(r2, "set_closure_criterion",
                           {"project_id": project, "legs": LEGS, "threshold": THRESHOLD})
                if "refused" in made:
                    r2.close()
                    print(json.dumps({"file": digest, "criterion": "refused"}))
                    differs = True
                    continue
                asked = os.path.join(work.name, "export.json")
                exported = ask(r2, "export_graph", {"stamps": True})
                held = [k for k in GRAPH.added_to("export_graph") if k in exported]
                if held:
                    r2.close()
                    raise SystemExit("reflow2's export holds a field flo2-core adds: " + ", ".join(held))
                with open(asked, "w") as f:
                    json.dump(exported, f)
            out = subprocess.run([example, asked], capture_output=True, text=True)
            if out.returncode != 0:
                r2.close()
                print(json.dumps({"file": digest, "flo2_core": "failed"}))
                differs = True
                continue
            ours = json.loads(out.stdout)
            pairs = [("closure", None, ours["closure"], ask(r2, "closure_report", {}))]
            for target, answer in ours["arrival"].items():
                pairs.append(("arrival", target, answer, ask(r2, "arrival_delta", {"target_id": target})))
            refusals = [(ours["names_nothing"], ask(r2, "arrival_delta", {"target_id": NAMES_NOTHING}))]
            if ours["neither"] is not None:
                refusals.append((ours["neither"]["answer"],
                                 ask(r2, "arrival_delta", {"target_id": ours["neither"]["id"]})))
            r2.close()
        except SystemExit as e:
            print(json.dumps({"file": digest, "reflow2": str(e)}))
            differs = True
            continue
        finally:
            work.cleanup()
        reasoning = ours["steps_of_reasoning"] > 0
        counts = collections.Counter()
        fields = collections.Counter()
        for label, target, o, t in pairs:
            t = said_as_here(t)
            if o == t or same_refusal(o, t):
                counts[label + "_match"] += 1
                continue
            if label == "arrival" and aimed_at_a_pin(target, o, t):
                counts["aimed_at_a_pin"] += 1
                continue
            counts["reasoning" if reasoning else label + "_differ"] += 1
            fields.update(f"{label}.{k}" for k in differing(o, t))
            if label == "closure" and "refused" not in o and "refused" not in t:
                for side in ("legs",):
                    a = {x.get("leg"): x for x in o.get(side) or []}
                    b = {x.get("leg"): x for x in t.get(side) or []}
                    for leg in sorted(set(a) | set(b)):
                        if a.get(leg) != b.get(leg):
                            fields.update(f"closure.{side}.{leg}.{k}" for k in differing(a.get(leg) or {}, b.get(leg) or {}))
        for o, t in refusals:
            counts["refusal_match" if same_refusal(o, t) else "refusal_differ"] += 1
        ok = not any(k.endswith("_differ") for k in counts)
        differs |= not ok
        print(json.dumps({
            "file": digest,
            "answers": len(pairs) + len(refusals),
            "steps_of_reasoning": ours["steps_of_reasoning"],
            "counts": dict(sorted(counts.items())),
            "fields_differing": dict(sorted(fields.items())),
            "ok": ok,
        }))
    return 1 if differs else 0


if __name__ == "__main__":
    sys.exit(main())
