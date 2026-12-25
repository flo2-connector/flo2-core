#!/usr/bin/env python3
"""Ask reflow2 0.105.0's `find_tools` the questions of crates/tools/tests/captured/find_tools.json again, once a tool joins
the kept ones, and write where it stands among them and how each answer marks it.

    python3 tools/reflow2-tests/find_tools_again.py <the reflow2-mcp 0.105.0 program>

Each answer must give the tools kept before in the order they were captured in, or nothing is written.
"""

import json
import sys

from program import Folder, Session
from reflow2_source import CAPTURED, kept_tools

FILE = CAPTURED / "find_tools.json"


def main():
    with open(FILE) as file:
        captured = json.load(file)
    kept, before = set(kept_tools()), set(captured["lines"])
    with Folder() as folder:
        session = Session(sys.argv[1], folder, "--profile", "full")

        def asked(query):
            answer = session.call("find_tools", {"query": query, "limit": 1000})
            return answer["result"]["structuredContent"]["items"]

        for case in captured["cases"]:
            items = asked(case["query"])
            order = [item["tool"] for item in items if item["tool"] in kept]
            assert [tool for tool in order if tool in before] == case["kept_in_order"], case["query"]
            case["kept_in_order"] = order
            for item in items:
                marks = {name: item[name] for name in ("also_called", "creates") if name in item}
                if marks and item["tool"] in kept - before:
                    case["marks"] = dict(sorted({**case.get("marks", {}), item["tool"]: marks}.items()))
        for tool in sorted(kept - before):
            item = next(item for item in asked(tool) if item["tool"] == tool)
            captured["lines"][tool] = {"summary": item["summary"], "parameters": sorted(item["parameters"])}
        session.stop()
    captured["about"] = captured["about"].replace(f"the {len(before)} kept tools", f"the {len(kept)} kept tools")
    captured["lines"] = dict(sorted(captured["lines"].items()))
    text = "{\n" + ",\n".join(
        f" {json.dumps(key)}: " + block(key, value) for key, value in captured.items()) + "\n}\n"
    with open(FILE, "w") as file:
        file.write(text)
    print(len(captured["cases"]), "questions;", sorted(kept - before), "joined")


def block(key, value):
    said = lambda v: json.dumps(v, ensure_ascii=False)
    if key == "cases":
        return "[\n" + ",\n".join(f"  {said(case)}" for case in value) + "\n ]"
    if key == "lines":
        return "{\n" + ",\n".join(f"  {said(tool)}: {said(line)}" for tool, line in value.items()) + "\n }"
    return said(value)


if __name__ == "__main__":
    main()
