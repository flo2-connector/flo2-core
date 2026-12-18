#!/usr/bin/env python3
"""The Agent Plugins check of flo2-core's plugin (docs/checks.md, section 2, row 10).

The specification ships schemas and no validator program, so this is its validation: plugin.json and mcp.json at
the repository root are validated against the specification's own schemas, copied unchanged into
tools/agent-plugins/ (SOURCE.txt there says from where), with the rules the specification's text adds and a schema
cannot hold:

- both files name the same version of the specification (section 7.2.2, rule 2);
- each stdio server's command is one token, a bare name or a path in the plugin starting with "./" (section 7.2.1);
- the fixed places, where present, are of the kind the specification names: skills/ a folder, mcp.json a file
  (section 6.2).

The copies are checked against their sums first, so a changed copy cannot pass for the specification's.

Needs: Python 3.9 or later and the jsonschema package. Run from anywhere: python3 tools/check-agent-plugin.py
It prints one line per finding and ends with 0 when there is none, 1 when there is one.
"""

from __future__ import annotations

import hashlib
import json
import sys
from pathlib import Path

import jsonschema

ROOT = Path(__file__).resolve().parent.parent
VERSION = "1.0.0"
SCHEMAS = ROOT / "tools" / "agent-plugins" / VERSION
SUMS = {
    "plugin.schema.json": "0a4aad95ce337878ad38802ebf0daa3fde76abe3f65400c86bcbb1ec0b3ab883",
    "mcp.schema.json": "6539175bfcdf43085855183e86da40ea94b166547a72b47ae9a0a390516d3acb",
}


def main() -> int:
    findings: list[str] = []

    schemas = {}
    for name, sum_ in SUMS.items():
        raw = (SCHEMAS / name).read_bytes()
        if hashlib.sha256(raw).hexdigest() != sum_:
            findings.append(f"tools/agent-plugins/{VERSION}/{name} is not the specification's copy: its sum differs")
        schema = json.loads(raw)
        jsonschema.Draft202012Validator.check_schema(schema)
        schemas[name] = schema

    documents = {}
    for manifest, schema_name in (("plugin.json", "plugin.schema.json"), ("mcp.json", "mcp.schema.json")):
        path = ROOT / manifest
        if not path.is_file():
            findings.append(f"{manifest} is not a file at the repository root")
            continue
        document = json.loads(path.read_text(encoding="utf-8"))
        documents[manifest] = document
        validator = jsonschema.Draft202012Validator(schemas[schema_name])
        for error in sorted(validator.iter_errors(document), key=lambda e: list(e.absolute_path)):
            where = "/".join(str(p) for p in error.absolute_path) or "(the document)"
            findings.append(f"{manifest}: {where}: {error.message}")

    plugin, mcp = documents.get("plugin.json", {}), documents.get("mcp.json", {})
    version_of = lambda doc: str(doc.get("$schema", "")).split("/schemas/")[-1].split("/")[0]  # noqa: E731
    if plugin and mcp and version_of(plugin) != version_of(mcp):
        findings.append(
            f"plugin.json names version {version_of(plugin)} of the specification and mcp.json {version_of(mcp)}"
        )

    for name, server in (mcp.get("mcpServers") or {}).items():
        if not isinstance(server, dict) or server.get("type") != "stdio":
            continue
        command = str(server.get("command", ""))
        if any(c.isspace() for c in command):
            findings.append(f"mcp.json: server {name}: the command is more than one token: {command!r}")
        elif "/" in command and not command.startswith("./"):
            findings.append(f"mcp.json: server {name}: a command with a folder in it must start with ./: {command!r}")
        elif command.startswith("./"):
            target = (ROOT / command).resolve()
            if ROOT not in target.parents:
                findings.append(f"mcp.json: server {name}: the command leaves the plugin's folder: {command!r}")

    skills = ROOT / "skills"
    if skills.exists() and not skills.is_dir():
        findings.append("skills is present and is not a folder")

    for finding in findings:
        print(finding)
    if findings:
        return 1
    servers = ", ".join(f"{n} ({s.get('type')}: {s.get('command')})" for n, s in mcp["mcpServers"].items())
    print(f"Agent Plugins {VERSION}: plugin.json and mcp.json are valid; servers: {servers}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
