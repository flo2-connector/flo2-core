#!/usr/bin/env python3
"""Make crates/tools/tests/captured/key_reads.json: what reflow2 0.105.0 answers to the key reads
(tools/key-reads/reads.json) on a made-up design that holds a record of every type and a link of every type.

    python3 tools/reflow2-tests/the_key_reads.py <the reflow2-mcp 0.105.0 program>

The calls are the ones tools/key-reads/key_reads.py makes of the list, but for the reads the list says flo2-core alone
can be asked. After the list or the design is changed, run this and then served_for_others.py, which asks the same calls
of reflow2 served for others.
"""

import sys
from pathlib import Path

from one_of_everything import one_of_everything
from program import Folder, Once, Session, as_kept, compact, written
from reflow2_source import CAPTURED, REPOSITORY

sys.path.insert(0, str(REPOSITORY / "tools/key-reads"))
from key_reads import calls_for  # noqa: E402

ABOUT = (
    "What reflow2 0.105.0 answers to the key reads (tools/key-reads/reads.json) on a made-up design that holds a record "
    "of each of its 28 record types and a link of each of its 71 link types (tools/reflow2-tests/the_key_reads.py). Said "
    'once: an object `{"#": n}` stands for `parts[n]`.'
)


def main():
    with Folder() as folder:
        session = Session(str(Path(sys.argv[1]).resolve()), folder)

        def data(tool, args):
            answer = session.call(tool, args)["result"]
            assert not answer.get("isError"), answer
            return answer["structuredContent"]

        document = one_of_everything(data("export_graph", {})["stamp"])
        taken = data("import_graph", {"document": document})
        written_down = taken["nodes_written"], taken["edges_written"]
        assert written_down == (len(document["nodes"]), len(document["edges"])), taken
        assert not {"skipped_edges", "twin_repairs", "dangling_node_refs"} & {k for k, v in taken.items() if v}, taken
        held = data("export_graph", {})
        for what in ("nodes", "edges"):
            assert len(held[what]) == len(document[what]), what
        calls = []
        for call in calls_for(held, alone=False):
            answer = as_kept(call["tool"], session.call(call["tool"], call["args"]))
            label = f"{call['read']}: {compact(call['args'])}" if call["args"] else call["read"]
            calls.append({"label": label, "tool": call["tool"], "args": call["args"], **answer})
        session.stop()
    once = Once()
    export, folded = once.fold(document), [once.fold(call) for call in calls]
    with open(CAPTURED / "key_reads.json", "w") as file:
        file.write(f'{{\n"about": {written(ABOUT)},\n"parts": [\n')
        file.write(",\n".join(map(compact, once.parts)))
        file.write(f'\n],\n"designs": [\n{{"design": "one of everything", "export": {compact(export)}, "calls": [\n')
        file.write(",\n".join(map(compact, folded)) + "\n]}\n]\n}\n")
    refused = sum("error" in call or bool(call["result"].get("isError")) for call in calls)
    print(f"{len(calls)} calls, {refused} refused, {len(once.parts)} parts")


if __name__ == "__main__":
    main()
