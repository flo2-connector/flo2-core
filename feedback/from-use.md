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
- **Fixed by:** pull request #203, merged to `main` on 2026-12-29 (f0e5d14); to be released in 0.3.0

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
