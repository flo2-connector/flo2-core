#!/usr/bin/env python3
"""build_gate.py: the build gate the build-gate skill sets up, which calls flo2-core on the committed design export.

Answers one question on every commit: does the committed design still describe this build? It reads the design
from the committed export, never the live `.flo2/graph`, which is gitignored, machine-local and single-writer. It
starts the flo2-core program on a new, empty store in a temporary folder, one call from the shell at a time
(`flo2-core --graph-path <tmp> --call TOOL --args JSON`), and writes nothing anywhere but that folder.

    python3 build_gate.py                               # design.json, the working folder as the root
    python3 build_gate.py --export docs/design/my-project.json
    python3 build_gate.py --gap-threshold 0.9

The build FAILS (exit 1) on any of seven, each printed with its name first:

    LINEAGE     the export does not record the hash of the one it replaced (read with git)
    IDENTITY    the design's graph_id changed with nobody saying so (read with git)
    INTEGRITY   the file no longer matches its own content hash (import_graph says so)
    ROUND TRIP  the design imported and exported again is not the file (import_graph, export_graph)
    DRIFT       a registered file changed or vanished with no accept (reconcile_artifacts, with each file's
                sha256 measured here from the working tree)
    GAP         an open anchored gap at or above --gap-threshold (detect_gaps)
    GAPS        the gap list came back shorter than the number of open gaps

What `loop_status` holds in `unanswered` prints as UNANSWERED, a note: it does not fail the build while flo2-core's
`clean` is reflow2's reading, until flo2-core is through build 8. Phase nudges and gaps below the threshold print
as notes. Exit codes: 0 the design and the build agree, 1 the gate failed, 2 the gate could not run (no export, no
flo2-core program, or a fault of its own), never a silent pass.

Standard library only. Needs the flo2-core program: --bin, $FLO2_CORE_BIN, or flo2-core on the PATH.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile
import traceback

# The times a record carries in a file: reflow2's, and flo2-core's own two (interface 11).
STAMPS = ("server_created_at", "server_changed_at")
WORDS_AND_ANSWER_STAMPS = ("server_words_changed_at", "server_answered_at")


def die(code: int, msg: str) -> None:
    print(f"build_gate: {msg}", file=sys.stderr)
    sys.exit(code)


def default_bin() -> str:
    return os.environ.get("FLO2_CORE_BIN") or shutil.which("flo2-core") or "flo2-core"


class Flo2Core:
    """The flo2-core program on a new store in `folder`, one call from the shell at a time."""

    def __init__(self, binary: str, folder: str) -> None:
        self.binary = binary
        self.graph = os.path.join(folder, "graph")
        # The holder's meeting place goes in the same folder, so nothing is left behind (detailed design 13, R7).
        self.env = {**os.environ, "XDG_RUNTIME_DIR": folder}

    def call(self, tool: str, args: dict) -> dict:
        try:
            done = subprocess.run(
                [self.binary, "--graph-path", self.graph, "--call", tool, "--args", "-"],
                input=json.dumps(args),
                capture_output=True,
                text=True,
                env=self.env,
            )
        except FileNotFoundError:
            die(2, f"the flo2-core program was not found: {self.binary} (set --bin or $FLO2_CORE_BIN)")
        if done.returncode != 0:
            said = (done.stderr.strip() or done.stdout.strip())[:2000]
            raise CallFailed(f"{tool} answered with exit {done.returncode}: {said}")
        return json.loads(done.stdout)


class CallFailed(Exception):
    pass


def hash_file(path: str) -> str:
    """The whole sha256 of the file, as flo2-core's checksums are written."""
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 16), b""):
            h.update(chunk)
    return f"sha256:{h.hexdigest()}"


def git(args: list[str], cwd: str) -> str | None:
    """A git command's output, or None when git is not there or the command failed: a project without git can still
    run the gate, and the two checks that read git are then not judged."""
    try:
        out = subprocess.run(["git", *args], capture_output=True, text=True, timeout=60, cwd=cwd)
    except (OSError, subprocess.SubprocessError):
        return None
    return out.stdout if out.returncode == 0 else None


def export_at(rev: str, root: str, rel: str) -> dict | None:
    out = git(["show", f"{rev}:{rel}"], root)
    if not out or not out.strip():
        return None
    try:
        return json.loads(out)
    except ValueError:
        return None


def lineage_anchor(root: str) -> str | None:
    """The commit an export on a branch replaces the file of: where the branch left the default branch. None on the
    default branch itself, or when none can be found: there the commit before is read."""
    for base in ("origin/HEAD", "origin/main", "origin/master", "main", "master"):
        merge_base = git(["merge-base", "HEAD", base], root)
        if not merge_base:
            continue
        head = git(["rev-parse", "HEAD"], root)
        if head and head.strip() == merge_base.strip():
            return None
        return merge_base.strip()
    return None


def export_pair(path: str, doc: dict) -> tuple[dict, dict] | None:
    """This export and the one it replaced, or None when git cannot say. Before a commit the file in the working tree
    is new and replaces the anchor's; in CI the file is HEAD's, and replaced the anchor's, or HEAD~1's on the default
    branch."""
    directory = os.path.dirname(os.path.abspath(path)) or "."
    top = git(["rev-parse", "--show-toplevel"], directory)
    if not top:
        return None
    root = top.strip()
    rel = os.path.relpath(os.path.abspath(path), root)
    if rel.startswith(".."):
        return None
    rel = rel.replace(os.sep, "/")
    head = export_at("HEAD", root, rel)
    if head is None:
        return None
    anchor = lineage_anchor(root)
    if head.get("content_hash") != doc.get("content_hash"):
        previous = export_at(anchor, root, rel) if anchor else head
        current = doc
    else:
        previous = export_at(anchor or "HEAD~1", root, rel)
        current = head
    if previous is None or previous.get("content_hash") == current.get("content_hash"):
        return None
    return current, previous


def check_lineage(path: str, pair: tuple[dict, dict] | None) -> str | None:
    if pair is None:
        return None
    current, previous = pair
    expected, actual = previous.get("content_hash"), current.get("prev_content_hash")
    if not expected or actual == expected:
        return None
    return (
        f"LINEAGE  '{path}' does not link to the export it replaced: it records {actual or 'nothing'} where "
        f"{expected} is expected. The design's history is independent of git and this severs it. flo2-core chains "
        f"an export from the file it replaces, so a branch writes its export once: restore the file from the base "
        f"branch (`git checkout <base> -- {path}`), export once on top of it, and commit."
    )


def check_identity(path: str, pair: tuple[dict, dict] | None) -> str | None:
    if pair is None:
        return None
    current, previous = pair
    was, now = previous.get("graph_id"), current.get("graph_id")
    if not was or not now or was == now:
        return None
    return (
        f"IDENTITY  '{path}' changed the design's name from '{was}' to '{now}'. `graph_id` is minted once and sits "
        f"inside the content hash, which is why every other check passes across a rename. The usual cause is a store "
        f"that minted a new id because nothing was imported before writing. If the rename is meant, commit it on its "
        f"own, with why."
    )


def nodes_of(doc: dict) -> dict:
    return {(n.get("node_type"), n.get("node_id")): n.get("properties", {}) for n in doc.get("nodes", [])}


def edges_of(doc: dict) -> dict:
    return {(e.get("edge_type"), e.get("from_id"), e.get("to_id")): e.get("properties", {})
            for e in doc.get("edges", [])}


def check_round_trip(doc: dict, back: dict, whole: bool) -> str | None:
    """The design imported and exported again, compared with the file record by record, then, when the file matches
    its own content hash (`whole`), by that hash."""
    before_n, after_n = nodes_of(doc), nodes_of(back)
    before_e, after_e = edges_of(doc), edges_of(back)
    lost_n = sorted(k for k in before_n if k not in after_n)
    lost_e = sorted(k for k in before_e if k not in after_e)
    gained_n = sorted(k for k in after_n if k not in before_n)
    gained_e = sorted(k for k in after_e if k not in before_e)
    changed = sorted(k for k in before_n if k in after_n and before_n[k] != after_n[k])

    def sample(items, n=5):
        shown = ", ".join(":".join(str(p) for p in k) for k in items[:n])
        return shown + (f" (+{len(items) - n} more)" if len(items) > n else "")

    parts = []
    if lost_n:
        parts.append(f"{len(lost_n)} node(s) did not survive: {sample(lost_n)}")
    if lost_e:
        parts.append(f"{len(lost_e)} edge(s) did not survive: {sample(lost_e)}")
    if changed:
        parts.append(f"{len(changed)} node(s) came back with different properties: {sample(changed)}")
    if gained_n:
        parts.append(f"{len(gained_n)} node(s) appeared that were not in the export: {sample(gained_n)}")
    if gained_e:
        parts.append(f"{len(gained_e)} edge(s) appeared that were not in the export: {sample(gained_e)}")
    if not parts and whole and doc.get("content_hash") and back.get("content_hash") != doc.get("content_hash"):
        parts.append(f"it came back with the content hash {back.get('content_hash')}, not {doc['content_hash']}")
    if not parts:
        return None
    return (
        "ROUND TRIP  this export does not survive being imported into flo2-core and written back out — "
        + "; ".join(parts)
        + ". The committed export is the only copy of the design that survives losing the gitignored store, so a "
        "lossy round trip is a backup that would not restore."
    )


def find_key(value, key: str):
    """The first value under `key` anywhere in a reply."""
    if isinstance(value, dict):
        if key in value:
            return value[key]
        value = list(value.values())
    if isinstance(value, list):
        for item in value:
            found = find_key(item, key)
            if found is not None:
                return found
    return None


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--export", default="design.json", help="the committed design export (default design.json)")
    ap.add_argument("--root", default=".", help="the folder artifact locations are relative to (default: here)")
    ap.add_argument("--bin", default=default_bin(), help="the flo2-core program")
    ap.add_argument("--gap-threshold", type=float, default=0.8,
                    help="anchored gaps at or above this severity fail the build (default 0.8)")
    ap.add_argument("--gap-reply-budget", type=int, default=5_000_000,
                    help="characters of reply to ask for (default 5,000,000): the gate wants every gap in full")
    opts = ap.parse_args()

    if not os.path.isfile(opts.export):
        die(2, f"no design export at '{opts.export}'. Commit one (export_graph to a path in the repository) and "
               f"point --export at it: the gate reads the committed design, never the live .flo2/ store.")
    try:
        with open(opts.export, encoding="utf-8") as f:
            doc = json.load(f)
    except (OSError, ValueError) as e:
        die(2, f"could not read '{opts.export}' as a design export: {e}")

    failures: list[str] = []
    notes: list[str] = []

    pair = export_pair(opts.export, doc)
    for found in (check_lineage(opts.export, pair), check_identity(opts.export, pair)):
        if found:
            failures.append(found)
    if git(["rev-parse", "--show-toplevel"], os.path.dirname(os.path.abspath(opts.export)) or ".") is None:
        notes.append("lineage and identity: not judged, the export is not in a git working tree")

    nodes = doc.get("nodes", [])
    has_stamps = any(k in n.get("properties", {}) for n in nodes for k in STAMPS)
    has_words = any(k in n.get("properties", {}) for n in nodes for k in WORDS_AND_ANSWER_STAMPS)
    if not has_words:
        notes.append("the export carries no words or answer times (export_graph with `stamps` and "
                     "`words_and_answer_stamps`), so what stands unanswered cannot be read from it")

    with tempfile.TemporaryDirectory(prefix="build-gate-") as tmp:
        server = Flo2Core(opts.bin, tmp)
        try:
            imported = server.call("import_graph", {"path": os.path.abspath(opts.export)})
        except CallFailed as e:
            die(2, f"could not import '{opts.export}': {e}")
        integrity = find_key(imported, "integrity_note")
        if integrity:
            failures.append(f"INTEGRITY  '{opts.export}': {integrity}. Re-export from the graph, or review what "
                            f"changed it.")

        try:
            back = server.call("export_graph", {"stamps": has_stamps, "words_and_answer_stamps": has_words})
            lossy = check_round_trip(doc, back, whole=not integrity)
        except CallFailed as e:
            lossy = f"ROUND TRIP  the design could not be exported again after import: {e}"
        hidden = find_key(imported, "hidden_characters")
        if lossy and isinstance(hidden, dict):
            more = hidden.get("fields_not_shown")
            lossy += (" The import takes hidden characters out of a design's words, and took some out of: "
                      + ", ".join(hidden.get("fields", [])) + (f" (+{more} more)" if more else "")
                      + ". Read those fields; import the export into the design and export it once more, and the two "
                        "agree.")
        if lossy:
            failures.append(lossy)

        observed = []
        for node in nodes:
            if node.get("node_type") != "Artifact":
                continue
            art, location = node.get("node_id"), (node.get("properties") or {}).get("location")
            if not location:
                notes.append(f"not judged: {art} carries no location, so there is nothing to measure")
                continue
            full = os.path.join(opts.root, location)
            if os.path.isfile(full):
                observed.append({"artifact_id": art, "present": True, "checksum": hash_file(full)})
            elif os.path.exists(full):
                notes.append(f"not judged: {art} is located at {location}, which is not a file")
            else:
                observed.append({"artifact_id": art, "present": False})
        if observed:
            try:
                drift = server.call("reconcile_artifacts", {"observed": observed, "exhaustive": True,
                                                            "budget_chars": opts.gap_reply_budget})
            except CallFailed as e:
                die(2, f"could not reconcile the registered files: {e}")
            if "budget" in drift:
                die(2, "flo2-core cut its reconcile reply to fit a budget, so the gate would judge a partial "
                       "list: raise --gap-reply-budget")
            for finding in drift.get("findings", []):
                kind, art = finding.get("kind"), finding.get("artifact_id")
                if kind in ("missing_artifact", "checksum_change"):
                    failures.append(f"DRIFT  {art}: {kind} — the build no longer matches the committed design. "
                                    f"Reconcile and accept two-sided (set_artifact_checksums), then re-export.")
                else:
                    notes.append(f"drift: {art}: {kind}")

        try:
            reply = server.call("detect_gaps", {"budget_chars": opts.gap_reply_budget})
        except CallFailed as e:
            die(2, f"could not list the gaps: {e}")
        budget = reply.get("budget") or {}
        if budget.get("listed", 0) < budget.get("of", 0):
            failures.append(f"GAPS   detect_gaps listed {budget['listed']} of {budget['of']} open gap(s); the rest "
                            f"were not shown, so this gate cannot judge them. Re-run with a larger "
                            f"--gap-reply-budget.")
        for gap in reply.get("items", []):
            anchored = bool(gap.get("affected_total", len(gap.get("affected_ids") or [])))
            severity = float(gap.get("severity", 0.0))
            line = f"{gap.get('id')} [{severity:.2f}] {gap.get('title')}"
            if anchored and severity >= opts.gap_threshold:
                failures.append(f"GAP    {line} — fix it, or accept it on the record (acknowledge_gaps).")
            else:
                notes.append(f"gap: {line}" + ("" if anchored else " (phase nudge)"))

        try:
            loop = server.call("loop_status", {"budget_chars": opts.gap_reply_budget})
        except CallFailed as e:
            die(2, f"could not read the loop: {e}")
        unanswered = loop.get("unanswered") or {}
        if unanswered.get("item_count"):
            notes.append(f"UNANSWERED  {unanswered['item_count']} item(s) behind {unanswered.get('source_count')} "
                         f"source(s) stand unanswered since the source's words changed; a note, not a failure, "
                         f"until flo2-core is through build 8")
        for source in unanswered.get("sources") or []:
            items = ", ".join(f"{i.get('id')} (looked, no change: {i.get('gap_id')})" for i in source.get("items", []))
            notes.append(f"UNANSWERED  {source.get('source')}: {source.get('count')} — {items}; wording only: "
                         f"{source.get('wording_only_gap_id')}")
        if unanswered.get("not_computed"):
            notes.append(f"UNANSWERED  {unanswered['not_computed']}")

    for note in notes:
        print(f"  note  {note}")
    for failure in failures:
        print(f"  FAIL  {failure}")
    if failures:
        print(f"\nbuild gate: FAILED — {len(failures)} finding(s), {len(notes)} note(s).")
        return 1
    print(f"\nbuild gate: OK — the design and the build agree ({len(notes)} note(s)).")
    return 0


def run_guarded() -> int:
    """`main()`, with the exit codes held: any fault the gate does not know is a 2, never a 1."""
    try:
        return main()
    except Exception:  # noqa: BLE001 — any unexpected fault is a gate that could not run
        traceback.print_exc()
        print("build_gate: the gate could not run — this is exit 2, not a gate failure", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(run_guarded())
