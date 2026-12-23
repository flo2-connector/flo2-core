#!/usr/bin/env python3
"""Ask reflow2 0.105.0 every captured call again, served for others behind a stand-in for the trusted gateway, and keep
the answers that are otherwise than the captured ones: crates/tools/tests/captured/served_for_others.json.

    python3 tools/reflow2-tests/served_for_others.py <the reflow2-mcp 0.105.0 program>

Each call carries what the gateway sends: the design the caller may read, a seat of its own, and as the caller the person
the call signs for, or nobody. The acceptance pass (crates/host/tests/the_acceptance_pass.rs) sends the same to flo2-core.
It takes a few minutes.
"""

import json
import os
import sys
from concurrent.futures import ThreadPoolExecutor

from captured_designs import designs
from program import Folder, Hosted, as_kept, written
from reflow2_source import CAPTURED

ABOUT = (
    "reflow2 0.105.0's answers to captured calls that are otherwise when it is served for others: the same designs and "
    "the same calls, on one reflow2 served over HTTP (`--registry-root`) behind a stand-in for the trusted gateway "
    "(`REFLOW2_TRUSTED_GATEWAY=flo2.io`), each call naming the design the caller may read, a seat, and as the caller the "
    "person the call signs for (tools/reflow2-tests/served_for_others.py). By capture, by design, by the call's place "
    "among the design's calls, from nought. A call whose answer is the captured one, but for the design's id, a clock "
    "and the program's name, is not here. An id of the design itself is written `<this design>`."
)

# What neither answer is held to: ids, clocks, counts of a session, and what says which program answered.
QUIET = {
    "_meta",
    "adopted_identity",
    "behind_record",
    "binary_mtime_unix",
    "content_hash",
    "elapsed_ms",
    "export_standing",
    "graph_id",
    "isError",
    "label",
    "liveness_of_this_seat",
    "minted_by",
    "origin",
    "search_index_rebuilt_on_open",
    "seat",
    "served_by",
    "session",
    "stamp",
    "would_adopt_identity",
}
# Whose replies are a text of flo2-core's own here, or say only which design and which process answered.
NOT_ASKED = {"design_identity", "get_instructions", "get_skill", "mint_seat"}


def signs_for(args):
    """The person a call signs for: who approves, answers, sends or claims, wherever the arguments name them."""
    if isinstance(args, dict):
        for name in ("approver", "answered_by", "sender"):
            if isinstance(args.get(name), str) and args[name].startswith("who:"):
                return args[name]
        if isinstance(args.get("contributor_id"), str):
            return args["contributor_id"]
        args = list(args.values())
    if isinstance(args, list):
        for inner in args:
            person = signs_for(inner)
            if person:
                return person
    return None


def quiet(value):
    if isinstance(value, dict):
        return {k: quiet(v) for k, v in value.items() if k not in QUIET}
    if isinstance(value, list):
        return [quiet(inner) for inner in value]
    return value


def said(call):
    """What an answer says: a refusal's words, or its data."""
    if call.get("refused"):
        return {"refused": call["refused"]}
    if "reply" in call:
        return {"data": quiet(call["reply"])}
    if "error" in call:
        return {"refused": call["error"]["message"]}
    result = call["result"]
    if result.get("isError"):
        return {"refused": result["content"][0]["text"]}
    text = (result.get("content") or [{}])[0].get("text")
    return {"data": quiet(result.get("structuredContent", {"text": text}))}


def played(hosted, place, design):
    """The answers to a design's calls that are otherwise, by their place."""
    session, mine, seat = hosted.open(place), hosted.id(place), 0
    prompts, otherwise = {}, {}

    def ask(tool, args, more=None):
        nonlocal seat
        seat += 1
        meta = {"reflow2/seat": f"seat-{seat}", "reflow2/readable_graph_ids": [mine]}
        person = signs_for(args)
        if person:
            meta["reflow2/writes_for"] = person
        meta.update(more or {})
        return session.call(tool, args, meta)

    for call in design["calls"]:
        for tool, args in call["before"]:
            answer = ask(tool, args)
            assert not answer.get("error"), (design["name"], tool, answer)
        text = json.dumps(call["args"]).replace("<this design>", mine)
        for theirs, here in prompts.items():
            text = text.replace(theirs, here)
        answer = as_kept(call["tool"], ask(call["tool"], json.loads(text), call.get("meta")))
        # A prompt's id is a hash of its text, which is the same; kept in case it is not.
        for old, new in zip(ids(call), ids(answer)):
            prompts[old] = new
        a, b = said(call), said(answer)
        if call["tool"] == "propagate_from" and "data" in a and "data" in b:
            a["data"].pop("design", None)
            b["data"].pop("design", None)
        if a != b and call["tool"] not in NOT_ASKED:
            kept = written(answer).replace(mine, "<this design>")
            kept = kept.replace(f"{hosted.root}/{place}/.reflow2", "<its folder>")
            otherwise[str(call["n"])] = json.loads(kept)
    return otherwise


def ids(call):
    data = call.get("reply") or (call.get("result") or {}).get("structuredContent")
    prompts = data.get("prompts") if isinstance(data, dict) else None
    return [prompt["id"] for prompt in prompts or []]


def together(program, group):
    """The answers of one group of designs, on a program of their own: it looks through its whole folder of designs at
    each request, so a thousand in one folder take many times as long as ten folders of a hundred.
    """
    documents = [design["export"] or {"nodes": [], "edges": []} for design in group]
    with Folder() as folder:
        hosted = Hosted(program, folder, documents)
        try:
            return [played(hosted, n, design) for n, design in enumerate(group)]
        finally:
            hosted.stop()


def main():
    program = os.path.abspath(sys.argv[1])
    asked = [design for design in designs() if not design["read_only"]]
    groups = [asked[n : n + 100] for n in range(0, len(asked), 100)]
    with ThreadPoolExecutor(4) as workers:
        done = workers.map(lambda group: together(program, group), groups)
        answers = [answer for group in done for answer in group]
    kept = {}
    for design, otherwise in zip(asked, answers):
        if otherwise:
            kept.setdefault(design["capture"], {})[design["name"]] = otherwise
    with open(CAPTURED / "served_for_others.json", "w") as file:
        captures = []
        for capture, of_design in kept.items():
            listed = []
            for name, calls in of_design.items():
                rows = ",\n".join(f'"{n}": {written(a)}' for n, a in calls.items())
                listed.append(f"{written(name)}: {{\n{rows}\n}}")
            captures.append(f"{written(capture)}: {{\n" + ",\n".join(listed) + "\n}")
        file.write(f'{{\n"about": {written(ABOUT)},\n"answers": {{\n')
        file.write(",\n".join(captures) + "\n}\n}\n")
    print(f"{len(asked)} designs, {sum(len(a) for a in answers)} answers otherwise")


if __name__ == "__main__":
    main()
