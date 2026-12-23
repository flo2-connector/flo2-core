#!/usr/bin/env python3
"""Make crates/tools/tests/captured/schemas_words.json: what reflow2 0.105.0's `describe_schema` says of each type whose
descriptions flo2-core says otherwise (crates/schema/src/said_otherwise.rs).

    python3 tools/reflow2-tests/schemas_words.py <the reflow2-mcp 0.105.0 program>

Each type is asked for whole, with the links it may carry, and three also held to a size, so that descriptions are cut.
The acceptance pass holds that every edit's words are met in some answer, but one that no answer gives.
"""

import sys
from pathlib import Path

from program import Folder, Once, Session, as_kept, compact, written
from reflow2_source import CAPTURED

ABOUT = (
    "What reflow2 0.105.0's `describe_schema` says of each type whose descriptions flo2-core says otherwise, whole, and of "
    'three held to a size (tools/reflow2-tests/schemas_words.py). Said once: an object `{"#": n}` stands for `parts[n]`.'
)

# Between them their own properties and the links they carry hold every description that is edited.
WHOLE = (
    "Artifact",
    "Capability",
    "ChangeEvent",
    "Component",
    "Constraint",
    "Contributor",
    "Decision",
    "DesignEpoch",
    "DimensionAssessment",
    "DriftEvent",
    "Flow",
    "Inference",
    "Interface",
    "Project",
    "Question",
    "Requirement",
    "Verification",
)
HELD = ("Artifact", "Project", "Requirement")


def main():
    asked = [(f"{name}, whole", {"node_type": name, "budget_chars": 200_000}) for name in WHOLE]
    for size in (4_000, 12_000, 30_000):
        asked += [(f"{n}, in {size}", {"node_type": n, "budget_chars": size}) for n in HELD]
    asked += [(f"{n}, what it needs", {"node_type": n, "required_only": True}) for n in WHOLE]
    calls, once = [], Once()
    with Folder() as folder:
        session = Session(str(Path(sys.argv[1]).resolve()), folder)
        for label, args in asked:
            answer = as_kept("describe_schema", session.call("describe_schema", args))
            calls.append({"label": label, "tool": "describe_schema", "args": args, **answer})
        session.stop()
    folded = [once.fold(call) for call in calls]
    with open(CAPTURED / "schemas_words.json", "w") as file:
        file.write(f'{{\n"about": {written(ABOUT)},\n"parts": [\n')
        file.write(",\n".join(map(compact, once.parts)))
        file.write('\n],\n"designs": [\n{"design": "the schema", "export": null, "calls": [\n')
        file.write(",\n".join(map(compact, folded)) + "\n]}\n]\n}\n")
    print(f"{len(calls)} calls, {len(once.parts)} parts")


if __name__ == "__main__":
    main()
