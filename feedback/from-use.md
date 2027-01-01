# Feedback from use

What got in the way while flo2-core was used on a real project, one entry each, newest last. It lives on the branch
`work`, which is pushed and never merged into `main`; the fixes go to `main` by pull request (AGENTS.md, "Feedback from
use").

**This repository is public. Write about flo2-core only:** the tool, the kind of argument, and flo2-core's own words. No
design text, no ids from a design, and no names of projects, hosts, people, places or internal paths.

Copy this form. If an entry already says it, add a line to that one: `- **Again:** <date>, <version>, <what was new>`.

```
## F-NNN — <what happened, in a few words>
- **Date / version:** YYYY-MM-DD, flo2-core X.Y.Z (`flo2-core --version`), the agent's model
- **Kind:** fault | missing | surprise | slow | idea
- **Tool:** the tool or flag, and the shape of its arguments (never the values)
- **Happened:** what it did, with its own words for a refusal, and the exit code
- **Expected:** what would have been right
- **Worked around by:** what was done instead, or "nothing"
- **In the design:** not yet
- **Fixed by:** not yet
```

## F-001 — A second `--call` made while one is running is refused at once
- **Date / version:** 2026-12-29, flo2-core 0.1.0, claude-opus-5-6
- **Kind:** fault
- **Tool:** any two `--call`s on one store at the same time (seen with `loop_status`, five at once: one ran, four refused)
- **Happened:** exit 1, "the store at … is held by another process". The served instructions say a command from the
  shell goes through the shared holder, "so there is nothing to stop first"
- **Expected:** the second call waits briefly, or goes through a holder, as those instructions say
- **Worked around by:** a rule there: one call at a time, and run it again if refused
- **In the design:** `fact:field-f-001-a-second-call-from-the-shell-while-one-runs-is-refused-at-once-2026-12-29` (2026-12-29)
- **Fixed by:** pull request #196, merged to `main` on 2026-12-29 (e19ef0f); released in 0.1.1

## F-002 — Nothing keeps the committed export current after a write
- **Date / version:** 2026-12-29, flo2-core 0.1.0, claude-opus-5-6
- **Kind:** missing
- **Tool:** every write through `--call`; `export_graph {path, overwrite}`
- **Happened:** a write leaves the committed export behind, and nothing says so. `sync_status` is not served either, so
  there is no call that says whether the file and the store agree
- **Expected:** an export path the project names once, written after each write (as reflow2 does), or at least a
  `loop_status` line saying the export is behind
- **Worked around by:** a rule there: export by hand after the last write and before every pull
- **In the design:** `fact:field-f-002-nothing-says-the-committed-export-is-behind-the-store-2026-12-29` (2026-12-29)
- **Fixed by:** pull request #199, merged to `main` on 2026-12-29 (c8f2e19); released in 0.2.0

## F-003 — No merge driver for the export
- **Date / version:** 2026-12-29, flo2-core 0.1.0, claude-opus-5-6
- **Kind:** missing
- **Tool:** the command line; reflow2 has `--merge-driver BASE OURS THEIRS`
- **Happened:** no such flag, so two people's exports would merge line by line
- **Expected:** the same flag, so that a shared repository needs one program and not two
- **Worked around by:** reflow2 stays installed for its driver, which merged flo2-core's exports cleanly in a trial
- **In the design:** `fact:field-f-003-no-merge-driver-for-the-export-file-2026-12-29` (2026-12-29)
- **Fixed by:** pull request #200, merged to `main` on 2026-12-29 (358adf4); released in 0.2.0

## F-004 — The instructions ask for friction reports and give nowhere to send them
- **Date / version:** 2026-12-29, flo2-core 0.1.0, claude-opus-5-6
- **Kind:** missing
- **Tool:** `get_instructions`; `get_skill` with `report-friction`
- **Happened:** the text says "If flo2-core gets in your way, say so", but no skill or tool for it is served, and no
  usage record is kept to draw a report from
- **Expected:** a named way to report from a machine that has only the shell
- **Worked around by:** this file and its branch
- **In the design:** `fact:field-f-004-the-instructions-ask-for-friction-reports-and-name-nowhere-to-send-them-2026-12-29` (2026-12-29)
- **Fixed by:** pull request #203, merged to `main` on 2026-12-29 (f0e5d14); released in 0.3.0

## F-005 — The installer waits without end when a download stalls
- **Date / version:** 2026-12-29, `tools/install.sh` of v0.1.0, claude-opus-5-6
- **Kind:** fault
- **Tool:** `install.sh` with `FLO2_CORE_VERSION=v0.1.0`, Linux x86-64
- **Happened:** it printed "fetching flo2-core-linux-x86_64.tar.gz" and then nothing for over five minutes, with no byte
  received. Seen once: a part of the same file came in about a second meanwhile, and a second run installed at once. Its
  `curl` is given no limit on connecting or on a stalled transfer
- **Expected:** it gives up on a stalled download, tries again, and says so
- **Worked around by:** stopping that `curl` and running the installer again
- **In the design:** `fact:field-f-005-the-installer-waits-without-end-when-a-download-stalls-2026-12-29` (2026-12-29)
- **Fixed by:** pull request #195, merged to `main` on 2026-12-29 (c7a0c2f); released in 0.1.1

## F-006 — Recording one finding in a member design takes about five calls, and the agent carries a hash between them by hand
- **Date / version:** 2026-12-31, flo2-core 0.5.0 and 0.6.0, claude-opus-5-6; the two checks below hold in 0.8.0 too
- **Kind:** missing
- **Tool:** `external_dependency`, `create_node`, `get_node`, `export_graph`, on a hub that pins the member's export
- **Happened:** after `record_finding` in the member, the agent exported it, read the hub's pin for its `as_read`, wrote
  `design_export_hash` into the pin with `create_node`, and exported the hub, all in one shell script with variables. VS
  Code held 14 of 16 commands with two or more calls for approval, and none of 41 with one call.
  `external_dependency` takes the hash itself, but with only `id` it is refused (exit 2): `name`, `source` and `version`
  are "required and was not given", though its description says re-declaring "keeps whatever you leave out".
  `create_node` with a made-up `design_export_hash` is accepted (exit 0) and says nothing
- **Expected:** a pin already there is refreshed by a small call, and a hash flo2-core works out is not written by hand
  without a word
- **Worked around by:** the long script
- **In the design:** `fact:root-cause-field-f-006-refreshing-a-member-designs-pin-has-no-small-call-so-the-agent-copies-the-hash-by-hand-in-one-long-command-2026-12-31` (2026-12-31)
- **Fixed by:** pull request #239, merged to `main` on 2026-12-31 (b14699d); released in 0.9.0

## F-007 — A record is saved without the links its own text names, and nothing says so
- **Date / version:** 2026-12-31, seen with flo2-core 0.6.0; the silent reply holds in 0.8.0 and 0.9.0 too; claude-opus-5-6
- **Kind:** missing
- **Tool:** `add_change_event` without `affected` or `answers`, with the ids of two findings in its text
- **Happened:** the change was saved (exit 0) with no link to either finding. Neither the reply nor `loop_status` said that
  its text names them. The agent had looked for `affected` with `describe_schema` and missed it: the arguments are under
  `input_schema` in the brief form and under `served.inputSchema` in the full one
- **Expected:** flo2-core links the two itself, marked as not confirmed; and work in one member of a hub that needs work in
  another is joined without the person having to say so
- **Worked around by:** nothing
- **In the design:** `fact:root-cause-a-record-is-saved-without-the-links-its-own-text-names-and-nothing-says-so-2026-12-31` (2026-12-31)
- **Fixed by:** in part, pull request #244, merged to `main` on 2026-12-31 (173073a), released in 0.10.0: the ids a text names in
  one design, and the hub guide. Pull request #247, merged on 2027-01-01 (732ceaf), released in 0.11.0: a pull request named in
  the text, where its repository is one the design pins. Not in them: a record of another design named by its id, a repository
  the design does not pin, and the two places `describe_schema` puts the arguments
