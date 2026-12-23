"""Every captured design as crates/tools/tests/shared/captures.rs reads it, for the script that asks them again."""

import json
from collections import Counter

from reflow2_source import CAPTURED

# The files that hold no call, and the one whose pinned designs come and go between its calls.
NOT_READ = {
    "find_tools",
    "find_tools_relation_corpus",
    "pins",
    "reflow2_tool_names",
    "served_for_others",
    "setups",
}


def whole(value, parts):
    """`value` with each `{"#": n}` in it made the part it stands for."""
    if isinstance(value, dict):
        if len(value) == 1 and "#" in value:
            return whole(parts[value["#"]], parts)
        return {name: whole(inner, parts) for name, inner in value.items()}
    if isinstance(value, list):
        return [whole(inner, parts) for inner in value]
    return value


def designs():
    """Each design: its capture, its name, the document it starts from or none, and its calls, each with its place `n`
    among them and, in `before`, the calls that set the design up before it."""
    setups = json.loads((CAPTURED / "setups.json").read_text())["setups"]
    found = []

    def add(capture, name, export, calls, read_only=False):
        before = setups.get(capture, {}).get(name, {})
        numbered = []
        for n, call in enumerate(calls):
            label = call.get("label", f"call {n}")
            more = {"n": n, "before": before.get(label, [])}
            numbered.append({"tool": capture, **call, **more})
        design = {"capture": capture, "name": name, "export": export}
        found.append({**design, "calls": numbered, "read_only": read_only})

    for path in sorted(CAPTURED.glob("*.json")):
        capture = path.stem
        if capture in NOT_READ:
            continue
        kept = json.loads(path.read_text())
        if isinstance(kept, list):
            by_design = {}
            for call in kept:
                by_design.setdefault(call.get("design", ""), []).append(call)
            for name, calls in by_design.items():
                add(capture, name, None, calls)
            continue
        parts, seen = kept.get("parts", []), Counter()
        for design in kept["designs"]:
            export = whole(design.get("export"), parts)
            if export and "stamp" not in export and "stamp" in kept:
                export["stamp"] = kept["stamp"]
            calls = whole(design.get("calls") or [], parts)
            if "detect_gaps" in design:
                room = {"budget_chars": 10_000_000}
                reply = design["detect_gaps"]
                calls = [{"tool": "detect_gaps", "args": room, "reply": reply}]
                calls[0]["label"] = "detect_gaps"
            name = design.get("design") or design.get("test") or ""
            seen[name] += 1
            if seen[name] > 1:
                name = f"{name}, design {seen[name]}"
            add(capture, name, export, calls, design.get("read_only", False))
    return found
