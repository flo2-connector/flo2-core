"""reflow2 0.105.0's source at its tag, read from a clone of its repository, and the test functions in it.

Nothing is checked out: every file is read with `git show v0.105.0:<path>`, so the clone's working tree is not touched.
"""

import json
import re
import subprocess
from pathlib import Path

TAG = "v0.105.0"
SERVER = "crates/reflow2-mcp"
REPOSITORY = Path(__file__).resolve().parents[2]
CAPTURED = REPOSITORY / "crates/tools/tests/captured"
SORTED = REPOSITORY / "crates/host/tests/reflow2-0.105.0/server-tests.tsv"

# A comment, a text, a character or a brace: what decides where a function ends.
_PIECE = re.compile(
    r"""//[^\n]*|/\*.*?\*/|(?<![\w])b?r(#*)".*?"\1|b?"(?:\\.|[^"\\])*"|'(?:\\[^']+|[^\\'])'|[{}]""",
    re.S,
)
_FUNCTION = re.compile(r"^[ \t]*(?:pub(?:\([^)]*\))? )?(?:async )?(?:const )?fn (\w+)", re.M)


def kept_tools():
    """The 74 tools flo2-core keeps."""
    listed = json.loads((REPOSITORY / "crates/tools/list.json").read_text())
    return {tool["name"] for tool in listed["tools"]}


def all_tools():
    """reflow2's 200 tools."""
    return set(json.loads((CAPTURED / "reflow2_tool_names.json").read_text())["names"])


def end_of(source, start):
    """Where the block that opens at or after `start` closes."""
    depth = 0
    for piece in _PIECE.finditer(source, start):
        if piece.group(0) == "{":
            depth += 1
        elif piece.group(0) == "}":
            depth -= 1
            if depth == 0:
                return piece.end()
    return len(source)


class Source:
    """The source at the tag, in a clone at `clone`."""

    def __init__(self, clone):
        self.clone = Path(clone).expanduser()

    def _git(self, *words):
        command = ["git", "-C", str(self.clone), *words]
        return subprocess.run(command, capture_output=True, text=True, check=True).stdout

    def read(self, path):
        return self._git("show", f"{TAG}:{path}")

    def files_named(self, under, ending):
        listed = self._git("ls-tree", "-r", "--name-only", TAG, under)
        return [path for path in listed.split("\n") if path.endswith(ending)]

    def files(self):
        """The Rust files of the server crate."""
        return self.files_named(SERVER, ".rs")


def functions(source):
    """Each function of a file: its name, and for each of that name where it starts and its block."""
    found = {}
    for match in _FUNCTION.finditer(source):
        opens = source.find("{", match.end())
        if opens < 0:
            continue
        block = source[opens : end_of(source, opens)]
        found.setdefault(match.group(1), []).append((match.start(), block))
    return found


def _is_a_test(source, start):
    """Whether the attributes right before a function make it a test."""
    before = source[:start].rstrip("\n").split("\n")
    while before and re.match(r"\s*(#\[|//|\)\]|[a-z_]+ = )", before[-1]):
        if re.match(r"\s*#\[(tokio::)?test", before.pop()):
            return True
    return False


def _called(text):
    """The names a text calls: one given as a text of its own, or a method."""
    named = set(re.findall(r'"(\w+)"', text))
    return named | set(re.findall(r"\.\s*(\w+)\s*\(", text))


def tests(source):
    """Every test function of the server crate, as (name in the sorted list, its file, its name, the tools it calls):
    those named in its body, and in each helper of the same file it calls, at any depth."""
    tools = all_tools()
    found = []
    for path in source.files():
        text = source.read(path)
        all_functions = functions(text)
        for name, places in all_functions.items():
            for start, block in places:
                if not _is_a_test(text, start):
                    continue
                read, to_read, calls = {name}, [block], set()
                while to_read:
                    body = to_read.pop()
                    calls |= _called(body)
                    for helper in set(re.findall(r"\b(\w+)\s*(?:::<[^>]*>)?\(", body)):
                        if helper in all_functions and helper not in read | tools:
                            read.add(helper)
                            to_read += [block for _, block in all_functions[helper]]
                short = path.removeprefix(SERVER + "/").removesuffix(".rs")
                found.append((f"{short}::{name}", path, name, calls & tools))
    return found
