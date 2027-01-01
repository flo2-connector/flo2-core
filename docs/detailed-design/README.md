# Detailed design, module by module

**Status: done. The owner closed step 5 on 2026-12-05** ("close step 5"), when the last of the thirteen detailed
designs, `host`, was agreed. The owner said on 2026-12-04 to start the detailed design module by module, after
step 3 (modules and interfaces) closed. This page says what each module's detailed design holds and the order they
were done in; each was agreed by the owner, as its own status says. Whether a module holds code is said
in each document's own line, under its status (it begins "Built:"), and a test reads that line against the code
(`crates/host/tests/status_lines.rs`).

## The order

Bottom layer first, so that each module is designed against the one under it as it will be, and not as guessed.

| # | Module | Built on | Interface documents it provides |
|---|---|---|---|
| 1 | `store` | nothing | [1, storage](../interfaces/01-storage.md) |
| 2 | `schema` | nothing | [2, schema](../interfaces/02-schema.md) |
| 3 | `graph` | `store`, `schema` | [3](../interfaces/03-read-view-and-write-batch.md), [4](../interfaces/04-a-kinds-rules.md), [5](../interfaces/05-list-of-changes.md) |
| 4 | `views` | `graph` | [14, derived results](../interfaces/14-derived-results.md) |
| 5 | `search` | `graph`, `views` | [15, text search](../interfaces/15-text-search.md) |
| 6 | `kinds` | `graph`, `schema`, `views`, `search`, `calc` | [13, what a kind offers](../interfaces/13-what-a-kind-offers.md) |
| 7 | `checks` | `graph`, `schema`, `views`, `kinds` | [6, a check](../interfaces/06-a-check.md) |
| 8 | `exchange` | `graph`, `schema` | [11, the import and export file](../interfaces/11-the-import-and-export-file.md) |
| 9 | `hub` | `graph`, `views`, `kinds`, `checks`, `exchange` | [8, find a design by its id](../interfaces/08-find-a-design-by-its-id.md) |
| 10 | `skills` | nothing | [16, the skill texts](../interfaces/16-the-skill-texts.md) |
| 11 | `tools` | every module above except `host`, `callpath` and `calc` | [7, a tool](../interfaces/07-a-tool.md), and with `callpath` and `host` [10](../interfaces/10-the-tools-as-a-client-sees-them.md) |
| 12 | `callpath` | `tools`, `hub`, `graph`, `kinds` | [9, a session](../interfaces/09-a-session.md) |
| 13 | `host` | `callpath`, `hub`, `store` | [12, what the gateway sends](../interfaces/12-what-the-gateway-sends.md) |
| 14 | `reconcile` | `graph` | [17, the design compared with what the outside reports](../interfaces/17-the-design-compared-with-what-the-outside-reports.md) |
| 15 | `planning` | `graph`, `schema`, `views`, `kinds`, `checks` | [18, increments](../interfaces/18-increments.md) |
| 16 | `calc` | nothing | [19, a calculation](../interfaces/19-a-calculation.md) |
| 17 | `sysml` | `graph`, `schema`, `views`, `kinds` | [20, a design in SysML](../interfaces/20-a-design-in-sysml.md) |

Plugin packaging is not a crate and has no detailed design of its own; it is written when `host` is.

The fourteenth, `reconcile`, was added on 2026-12-14, after step 5 was closed, when the owner added the module. It
is out of the order above only in its number: it is built on `graph` alone, and `tools` uses it. Its document was
agreed by the owner the same day.

The fifteenth, `planning`, was added on 2026-12-30, by the owner's word. Its document is made of the sections of
detailed design 7 on increments, which moved with the code, and of what is new.

The sixteenth, `calc`, was added on 2026-12-31, by the owner's word. It is a shared module, and `kinds` is built on it.

The seventeenth, `sysml`, was added on 2027-01-01, by the owner's word.

## What each document holds

1. **What the module is for**, in a sentence, and the interfaces it provides and uses.
2. **Its parts**: the crate, its files and its public types, with a diagram.
3. **How each ask is carried out**, ask by ask, as far as the module's own interface documents list them.
4. **Choices**, each with the ways it could go, a recommendation and why. A choice the owner has not made stays
   marked proposed.
5. **Failures**: what each one is, where it comes from and what the caller is told.
6. **Threads, memory and disk**: what waits, what is held and for how long, and which numbers are set by
   measurement.
7. **What comes from reflow2 0.105.0**: the files it draws from, what is kept and what changes.
8. **Tests**: which planned checks it runs and the tests of its own rules.
9. **Changes it asks of an interface document.** Where detailed design shows an interface line is wrong or cannot
   be kept, it says so here. The interface document is changed only on the owner's word.
10. **Left for the owner**, with a recommendation each.

A module's document arrives when the owner has ruled on its section 10.
