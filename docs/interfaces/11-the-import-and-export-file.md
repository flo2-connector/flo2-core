# Interface 11: the import and export file

**Status: proposed on 2026-12-02. On that day the owner agreed the points listed as decided in section 8; the rest
is not agreed yet.** It is one of the three outward interface documents that section 4 of the
[module list](../modules.md) calls for. It says what the file that carries a design in and out holds, what an
export promises, and what an import does with a file.

**Built:** `exchange` holds code, since build 2 of 8.

It is built on the requirement that every flo2.io design can be imported without loss, on
[reflow2 as found](../reflow2-as-found.md), sections 2 and 8, on a reading of reflow2 0.105.0's source for this
document, and on interfaces [2 (schema)](02-schema.md) and
[3 (read view and write batch)](03-read-view-and-write-batch.md).

**This document found that interfaces 2 and 3, as first written, said more than reflow2 does about an import.**
Section 6 sets the two side by side. The owner chose on 2026-12-02 (section 8), and interfaces 2 and 3 were
reworded the same day.

## 1. The sides

| Side | Who | What it does at this boundary |
|---|---|---|
| Provides | flo2-core's `exchange` | writes the file from a read view; reads the file into an import batch |
| Uses | reflow2 0.105.0, and flo2.io, which holds designs made by it | writes files flo2-core must read |
| Uses | a person or an agent | keeps a design as a file, compares two files, moves a design from one place to another |

Inside flo2-core, `tools` uses `exchange`: the handler of `export_graph` hands it a read view, and the handler of
`import_graph` hands it the open design ([interface 7](07-a-tool.md), section 5). Added on 2026-12-03, so that
this allowed use is written down.

`hub` uses `exchange` too, for one thing: the content fingerprint of a design's export. `upstream_status`
tells whether a pinned design has moved by comparing that fingerprint with the one kept when the design was
pinned, and `external_dependency` takes the one that is kept. The fingerprint is worked out from the export;
the one written inside it is not trusted, as in reflow2 0.105.0. Built on 2026-12-22 (build 8, step 2):
`exchange::fingerprint` answers it from a read view, through the one function that makes an export, so a
fingerprint and an export's content hash cannot come to differ. Decided by the owner on 2026-12-04, when the
other way was to take `exchange` off `hub`'s list ([interface 8](08-find-a-design-by-its-id.md), section 8).

**The export of a design another one pins is read on a person's own machine** (built on 2026-12-22, build 8, step 12;
[interface 8](08-find-a-design-by-its-id.md), sections 3 and 5). `host` opens the file and `tools` hands its text to
`exchange`. Two things are taken of it. What a watch needs is read from the document as it stands: its design's id, its
content hash worked out again from it, and its records' ids, so the fingerprint is the one reflow2 works out from the
same file, whichever program wrote it, and with the times a file made with `stamps` carries. To be searched or read it
is imported into an empty design in memory, by the rules of any import: one a later version wrote, or that the schema
faults, is refused there and still watched, as in reflow2. `schema_version` is compared with nothing; `reflow2_version`
is compared by an import alone.

**Such an export may be a folder** (built the same day): reflow2's layout of one file for each record and one for each
link, which its `export_graph` writes at a path that is a folder. `host` hands the files over one at a time, each with its
place, and `exchange` makes of them the document of section 2: the id from `design.json`, the records and links from their
files, in an export's order whatever order the files came in. So its content hash is the one the same design has in one
file, and a baseline reflow2 took of either holds. A file's own `content_hash` and `prev_item_hash` are read past: they are
no part of the design's content. What a folder may hold, and what is said of one that is no design, is in interface 8,
section 3. No tool imports a folder or exports to one (section 3, below).

```mermaid
flowchart LR
  reflow2["a design held by reflow2 or flo2.io"]
  file["the export file"]
  core["flo2-core: exchange"]
  design["a design held by flo2-core"]
  reflow2 -- "export_graph" --> file
  file -- "import_graph" --> core
  core -- "one import batch, all or nothing" --> design
  design -- "a read view" --> core
  core -- "export_graph" --> file
```

## 2. The file

The file is reflow2 0.105.0's export file, unchanged: one JSON document. flo2-core reads every file reflow2
0.105.0 writes, and writes a file reflow2 0.105.0 reads.

| Field | What it holds |
|---|---|
| `taken_at` | the working tree the export was taken from: its branch, its commit and whether it held uncommitted changes, as reflow2 0.105.0 writes it from git. flo2-core reads a file that has one and never makes one: an export it makes carries none (settled 2026-12-15) |
| `stamp` | which file format it is and which program wrote it: `reflow2_version` is the format's version, the reflow2 version whose file it is, which reflow2 compares with its own when it reads one (flo2-core writes 0.105.0); `written_by` names the program and its version (flo2-core writes its own; reflow2 0.105.0 writes none, and reads a file that has one). Outside the content hash. May be absent in a file to be read. `written_by` added on the owner's word of 2026-12-06 |
| `content_hash` | a SHA-256 of the design's content: the records, the links and the design's id, written compactly with every name in sorted order. `taken_at` is not part of it |
| `prev_content_hash` | the content hash of the file this one replaced, when it replaced one |
| `reading_notes` | notes for a reader of the file, such as what was left out and why |
| `graph_id` | the design's id |
| `nodes` | every record of every type. Each: its type, its id, its properties |
| `edges` | every link. Each: its type, the ids of both ends, its properties |

## 3. What an export promises

1. **Everything.** Every record of every type and every link, including types no kept tool can make.
2. **The same design gives the same bytes.** Types are in sorted order, records by id, links by type and ends,
   and every name inside a record in sorted order. Two exports of an unchanged design differ only in `taken_at`,
   so a file kept under version control changes only when the design does.
3. **The hash is of the content.** Anyone can work it out again from the file and compare.
4. **Times are left out unless asked for.** A record's created and last-changed times are not in the file unless
   the caller asks for them (`stamps`). When they are, they are stated as data, and they are inside the content
   hash, so an export with times and one without have different hashes (section 8).

   **Two more times ride only when they are asked for by name (added 2026-12-17; interface 3, rule 9).**
   `export_graph` takes one argument reflow2 0.105.0 does not, `words_and_answer_stamps`
   ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11). With it and `stamps`, a record that holds
   the time its words last changed carries it as `server_words_changed_at`, and one that holds the time it last
   answered carries it as `server_answered_at`: inside the record, beside `server_created_at` and
   `server_changed_at`, and inside the content hash. A record that holds neither carries neither. Without the
   argument no export carries either name, whatever times the records hold: an export with `stamps` and one
   without are each byte for byte what they were before the times were kept, because the file made with `stamps`
   is the one handed to reflow2 0.105.0, and section 7 says what reflow2 does with the two names. The argument
   given without `stamps` carries nothing more.
   **What a file with no times does not carry, seen on the key reads (2026-12-23; [the checks](../checks.md),
   section 6).** Imported somewhere else, a design exported with both arguments answers as it did. Exported without
   them it holds every record and link, and three things are gone with the times: when each record was made and
   changed; the order of the open increments, and what moved each last; and what stands unanswered after words
   changed. So an export made to move or to keep a design takes both arguments, and `last_written` beside them where who wrote each
   thing is to go with it. The design's name is in neither file:
   the new folder gives it one.
   **Who each record and link was last written for rides only when it is asked for too (added 2027-01-01).** With
   `export_graph`'s argument `last_written`, a record or link somebody is known for holds a member more beside its
   properties: `"last_written": {"for": "who:mia", "through": "who:bot"}`, the person and the agent, either left out where
   it is not known. It needs no `stamps`. It is no property and is outside the content hash, so the hash is the same with it
   and without, and a program that does not know the member, reflow2 0.105.0 and an earlier flo2-core among them, leaves it
   out and still finds the hash right. It is off unless asked for because it names people, and a file is often handed on.
5. **It is read from one view.** An export is as of one commit, whatever is written while it runs, and it makes
   no writer wait.
6. **It says what it left out.** reflow2 leaves out an artifact's checksum when it equals the one its accepting
   change recorded, and says so in `reading_notes`. flo2-core does the same, so the two programs' files of one
   design are equal.

`export_graph`'s arguments are reflow2's: `path` to write to a file, `overwrite` to allow replacing one,
`accept_divergence` to write even though the file there holds work this design does not, and `stamps`; and one of
flo2-core's own, `words_and_answer_stamps` and `last_written` (rule 4, added 2026-12-17 and 2027-01-01). With no
`path` the document is the reply. With a `path` (decided 2026-12-05, [detailed design 8](../detailed-design/08-exchange.md), choice X3): hosted, it
is refused in the words `import_graph` uses, but for the way on: where `import_graph` says to send the document,
this says to call `export_graph` without `path` (settled 2026-12-15); on the stdio way of running, the handler in
`tools` writes one file,
refuses an existing file without `overwrite`, chains `prev_content_hash` from the file it replaces, and refuses
without `accept_divergence` when the file there holds records or links this design does not. reflow2's layout of
one file per record, as something to write or to import, its reading of git and its record of the last export are not
carried, to start; a path for that layout is refused, saying so. With no record of the last export, a design's own deletions since then
also count as the file holding more, so `accept_divergence` is asked for a little more often than in reflow2.

## 4. What an import does

`import_graph`'s arguments are reflow2's.

| Argument | What it does | Unless asked |
|---|---|---|
| `document` or `path` | the file itself, or where to read it. Hosted, `path` is refused and the file is sent as `document` | one of the two is required |
| `merge` | a record the design already holds keeps the properties the file leaves out | off: the file states each record whole, and a property it leaves out is removed |
| `add_only` | a record or link the design already holds is a fault | off |
| `proposals_only` | a record that would arrive settled, or a change to anything settled, or an approver's signature, is a fault | off |
| `accept_newer` | read a file written by a later version than this program | off: refused |
| `check_only` | do the whole import, report, and write nothing | off |

1. **One batch, all or nothing.** Either every record and link of the file is in the design after the import, or
   the design is as it was. An import or a check whose call is cancelled before its commit writes nothing
   (interface 9, rule 7; since 2026-12-20).
2. **Every fault is listed, not only the first**, so a file can be put right in one pass.
3. **Only the rules registered to run on an import run** (interface 4, rule 3): the ones reflow2 0.105.0 runs at
   its one record write and one link write, which an import goes through too. They are: a signature in someone else's name is refused; intent settled when the call has nobody established is refused; a link that would make a line of reasoning circular, give a step a second conclusion, or make a failed route support something is refused; and an acting agent is recorded beside an author link. No other
   rule runs. An import is not refused because a record reads like an existing one, or because a settled record
   carries no signature made here; the report says how many arrived settled without one. (Changed on 2026-12-05,
   [detailed design 8](../detailed-design/08-exchange.md), choice X2, from "no kind's rules run", which would have let a hosted import forge a
   signature.)
4. **One-time conversions are done here, and nowhere else.** The three that reflow2 does each time it opens a
   design (an older form of the author link; an older way of linking an artifact to a verification; a paired
   property and link that have drifted apart) are done as the file is read, and the report names each one made.
   Opening a design then scans nothing (rule 6 of the module list).
5. **An empty design takes the file's id.** A design that already has an id keeps it, and the report says which
   happened.
6. **The report says what was written**: how many records and links, what was converted, which defaults the
   program filled in that the file did not state, which links were skipped and why, and, for a check, what would
   have been written and whether it would have been refused. It also counts the steps of a line of reasoning the
   file holds, and names the reads that say how they read (decided on 2026-12-03; until 2026-12-24 it said that
   flo2-core stores them and does not evaluate them). The count is of the records of the step type, made as the file
   is read.
7. **Hidden characters are taken out of a document's texts, and the reply says so** (the owner's word of 2026-12-23;
   until then a document was stored as given, as in reflow2, and the reply said what it held). The cleaning is
   `graph`'s, the one every other write goes through, over each text a record's or a link's properties hold, at any
   depth. `hidden_characters` in the reply says how many were taken out, of which kinds, and from which fields, the
   first 20 named and the rest counted; a check says it of what the import would do.
   - *An id is never cleaned, it is a fault*, since the cleaned one would name another record: a record's own id, a
     link's two ends, the design's where an empty design would take it, and one in a property declared to name a
     record or paired with a link. An import knows from the file and the schema which texts are ids, so it guesses at
     none: a text that only reads like one, such as an address, is cleaned. (Stage 3 of the call path has no schema to
     ask, and refuses any text that reads as an id; [interface 7](07-a-tool.md), section 4.)
   - *A property's name is not cleaned*, here or on any other write.
   - *The file is judged as it came.* Its content hash is worked out of the file before anything is taken out, so a
     file that holds such characters and matches its own hash gives no `integrity_note`.
   - **What is stored is then not what the file holds, and an export of it has another content hash.** That is so of a
     design whose stored words hold such a character, brought in by an import before this date or held by reflow2: it
     does not come back byte for byte from an export and an import. The reply says it. One of the 80 designs measured on
     2026-12-02 is one ([the checks](../checks.md), section 10).
   - *It settles.* The same document again changes nothing, though its reply says again what the file holds; and a design
     so cleaned comes back byte for byte from its own export.
   - *A pinned design* (section 1) is watched by its file as it stands, so its fingerprint does not move. Read or
     searched, it is an import and shows the cleaned text; one with such an id is `unreadable`, with why, and still
     watched.
8. **Which stored values settle intent is handed in.** The table is `kinds`': a record type, the property read,
   and when its value settles. `tools` hands it to each import, and `proposals_only` and the report's count of
   records arriving settled without a signature read it. `exchange` keeps no copy.
9. **The two times reflow2 0.105.0 does not know come back with the two it knows (added 2026-12-17).** A record
   in the file that carries `server_words_changed_at` or `server_answered_at` is stored with that time, when it
   reads as a time flo2-core writes, and the design's newest such time is raised to it, so the next time written
   here is later than any the file brought (interface 3, rule 9, which also says what a file that brings neither
   leaves a record with). Neither is stored as a property. The report counts nothing for them.
   **Who a file says wrote a record or link last is kept as the file's word (added 2027-01-01)**: marked as brought in, and never
   taken for something seen here. Where the file says nobody, what the import made or changed has nobody known: whoever ran it
   did not write it. A name with a hidden character is a fault, as an id is (rule 7).
10. **The schema version in a file's stamp is compared with nothing**, as in reflow2 0.105.0, whose import of one file
    compares the format's version (`reflow2_version`) alone (read from its source, 2026-12-22). A file stamped with
    another schema version is imported as any other: what it holds is checked against the schema here, a type not
    known is a fault, and a property not declared is kept. The design it goes into stays under the version it is
    written under ([detailed design 2](../detailed-design/02-schema.md), section 3), an empty design that takes the
    file's id included. Held since 2026-12-22 by `crates/exchange/tests/restated_from_reflow2.rs`,
    `a_file_stamped_with_another_schema_version_imports_as_any_other`.
    What the file holds is asked, and not its stamp (added 2026-12-31): a file that would leave the design with a record of
    a type that came with a later version of the schema than the design's own is refused, unless the design or the file
    holds its owner's word that it may ([detailed design 2](../detailed-design/02-schema.md), section 3). An export's stamp
    gives the version its design is under.

11. **What an import replaces is kept** (the owner's word of 2026-12-23; until then it was kept nowhere, as in
    reflow2). When the document replaced or removed a value of a record the design held, what the record held, with the
    links it had, is kept in a snapshot, the one a revise takes: pinned to the epoch `epoch:preserved-on-write`, and
    not taken when a snapshot already holds it.
    - *The reply names the record and where*, in `prior_state_preserved`: how many records, and the first 10 with
      their snapshots. The rest are found from the record, by its HAS_SNAPSHOT links. So the reply does not grow with
      the document. A record brought in as it stands is not named, nor one that only gained a value.
    - *It is asked once the whole document is in the batch*, so a snapshot the document brings counts as one that
      holds the earlier content, and is never written over. The links kept are the ones the record had before.
    - *A link's own properties are kept with a record that changed*, among its links. A link written over beside records
      that did not change is not kept, as no other write keeps one: this rule is of records.
    - *It is one batch still.* The snapshots are in the import's own batch, and go with it when it is let go: a check
      says what would be kept and writes nothing. They are written here and now and are stamped so, where the file's
      own records have the times it brings.
    - *Into a design that holds none of the document's records nothing is replaced*, so a restore or a move into an
      empty design stores the document and nothing beside it.
    - *How content is kept is handed in*, as the table of rule 8 is: it is `kinds`', and `exchange` may use only
      `graph` and `schema`. A record may have 64 snapshots in one epoch; past that the import stands, as any write
      does, and the reply names the record under `not_preserved_nodes` with why.

## 5. Failures

| Failure | When | What the caller is told |
|---|---|---|
| Not an export file | the document cannot be read as one | what was wrong, and where |
| Written by a later version | the stamp is newer than this program and `accept_newer` was not given | both versions, and what reading it anyway would do |
| Faults | section 6 | every fault, each naming its record or link; nothing was written |
| Too large | hosted, the request is over the size the host allows (4 MiB in reflow2) | the size and the limit |
| A file would be replaced, or work would be lost | an export to a `path` that exists, without `overwrite`; or the file there holds work this design lacks, without `accept_divergence` | which, and the argument that allows it |
| Busy | another batch is open | interface 3 |

## 6. What reflow2 0.105.0 does with a file the schema faults, and what interfaces 2 and 3 first said

| Case | reflow2 0.105.0 | Interfaces 2 and 3, as first written |
|---|---|---|
| A record or link the schema refuses | the whole import is refused, and every fault is listed | "an import is not refused"; the record is stored and the finding reported |
| A link whose end is in neither the file nor the design | the link is skipped and named in the report; the rest is imported | "reports a link whose end is missing and keeps it" |
| A property the type does not declare | kept | kept |
| A missing property that has a default | filled in, and counted in the report | filled in |
| A record a kind's rule would refuse | imported; no such rule runs | imported; no such rule runs |

The first two rows differed. Interfaces 2 and 3 were written from the requirement that nothing is lost on import;
reflow2's tool is stricter than that, and `import_graph` is a kept tool whose behaviour is to stay.

Both can be true at once only if they are two things: the tool behaves as reflow2's does, and moving a whole
design across is allowed to keep what the tool would refuse. The owner agreed that on 2026-12-02 (section 8). Rule
2 of interface 2 and rules 6 and 7 of interface 3 now say what the reflow2 column says.

## 6a. Two exports joined

Built on 2026-12-29, on the owner's word, for people who share a design by an export kept in a git repository (F-003, reported
from use). Git joins a JSON file line by line, so two people who changed different parts of a design are stopped, or get a
file that reads and says what neither wrote. `flo2-core --merge-driver BASE OURS THEIRS [PATH]` is git's merge driver for the
file: it takes the export both come from and the two made from it, and joins them record by record, link by link and value by
value. Once in each clone, and one line in `.gitattributes`:

```text
git config merge.flo2-core.driver 'flo2-core --merge-driver %O %A %B %P'
design.json merge=flo2-core
```

1. **What one side changed is taken, and what both changed alike is taken once.** The file that comes out is ours with theirs
   merged in: `prev_content_hash` is ours', the stamp is ours', and the records and links are in an export's order. A record or
   link that comes out as one side held it says who wrote it last as that side's file does; one made of both says nobody.
2. **What both changed differently is asked, never picked**: one value of a record or link, one id of two types, and a record
   or link one side took out while the other changed it. A record one side took out is asked about too when the other drew or
   changed a link to it.
3. **While anything is left to ask, nothing is written** and the run ends with 1, so git leaves the path unmerged. Each
   conflict is printed with its id, what each side holds and the commands that finish it: the same flag with
   `--decide ID=base|ours|theirs` for each, on the three files taken from git's index. An id is the same each time for the
   same difference against the same base. An answer to a conflict there is not is refused.
4. **A file new on both sides has no base**: git hands over an empty file, read as a design with nothing in it.
5. **Refused, with ours as it was**: a file that is no export, and exports of two designs. A file that does not match its own
   `content_hash` is joined, and said.
6. No design is opened, and hosted there is none of this.

## 7. Different from reflow2 0.105.0

| In reflow2 | Here | Finding answered (reflow2 as found) |
|---|---|---|
| An import stores hidden characters, says so, and keeps nothing of what it replaces | it takes them out and says so, refuses an id that holds one, and keeps what it replaces, naming the records (section 4, rules 7 and 11; built 2026-12-23) | none; the owner's word of 2026-12-23 |
| An import writes through the same functions as any write, with a mode | `exchange` opens an import batch, which only it can open | the `exchange` entry of the module list |
| Three conversions of old data run every time a design is opened, by scanning | done once, as a file is imported | section 2, opening a design |
| An export holds the design's one lock while it reads everything | an export reads one view | section 8, row 1 |
| A file beside the store is exported again, whole, after each burst of writes, and hashed | not to start (section 8) | section 8: the file export |
| A stamp carries a keyed seal showing which store wrote it | no seal (section 8) | none; interface 3 left it to this document |
| What a check did not show is in the prose of its `findings` | it is a property of the Verification, `does_not_show`, which reflow2's schema does not declare. The file carries it as it carries every property. reflow2 0.105.0 imports such a file with no fault, keeps it, shows it in `get_node` and writes it in its own exports, the content hash equal to the file's (measured 2026-12-23 on a made-up design, there and back) | none; the owner's word of 2026-12-23 ([interface 10](10-the-tools-as-a-client-sees-them.md), section 11) |
| An export with `stamps` carries two times of each record, `server_created_at` and `server_changed_at`, and no argument asks for another. A property under any other name is an ordinary one: 0.105.0 imports a file that carries `server_words_changed_at` and `server_answered_at` with no fault, keeps both as properties the schema does not declare, shows them in `get_node`, and writes them in its own exports, with `stamps` (the content hash equal to the file's) and without (measured 2026-12-17 on a design of two made-up records) | `export_graph` takes one argument more, `words_and_answer_stamps`: with it and `stamps` the file carries those two names too, on each record that holds the time, and on import they are stored as the record's times and never as properties. Without it every export is reflow2's, so a file made for reflow2 never holds the names (section 3, rule 4, and section 4, rule 9) | none; added for the increment "a change leaves something owed", step 1. An added argument: [interface 10](10-the-tools-as-a-client-sees-them.md), sections 8 and 11 |
| Nothing in a file says who a record or a link was last written for | `export_graph` takes `last_written`: with it each record and link somebody is known for says so, in a member beside its properties and outside the content hash, and an import keeps it as the file's word (section 3, rule 4, and section 4, rule 9) | none; the owner's word of 2027-01-01 |

## 8. Decided by the owner, and not decided

Decided earlier, and repeated here because this interface rests on it: every flo2.io design can be imported
without loss; the schema files are copied at 0.105.0.

Decided on 2026-12-02:

- **What an import does with a record or link the schema faults** (section 6). `import_graph` behaves as reflow2's
  does: it refuses the whole import and lists every fault, and it skips and names a link with a missing end. Rule
  2 of interface 2 and rules 6 and 7 of interface 3 were reworded to say that an import batch can keep what the
  schema faults when `exchange` asks it to, and the tool does not ask.
- **"Keep everything" waits on a measurement.** A second way, which stores what the tool would refuse and reports
  it, matters only if a real flo2.io design holds something the 0.105.0 schema refuses. So before step 5 every
  design on flo2.io is exported and each file is checked against the copied schema. "Keep everything" is built
  only if a design needs it, and then only for importing from the shell, never for an agent's tool call. The
  measurement was run the same day and no design needs it (below), so it is not built.
- **A stamp keeps no seal** (left open by interface 3). In reflow2, exported times read as "recorded here" only in
  the store whose key sealed them; anywhere else they read as imported. `graph` already records, for each record,
  whether its times were written here or came in with an import, by which kind of batch wrote them (interface 3),
  and that is the same distinction without a key to keep. Times from a reflow2 file arrive as stated and read as
  imported.
- **No export file is kept current after writes, to start** (left open by interface 5). reflow2 does it only when
  started with a setting for it, and raises a finding when a design has never been exported. Hosted, flo2.io keeps
  its own backups; on a person's machine `export_graph` with a `path` is one call. It can be added later as a
  consumer that follows behind (interface 5) without changing anything else. The finding that a design was never
  exported is left out with it. So are the reports that compare the design with a saved copy (what the store
  holds that the copy does not, and whether a shared copy moved since the session last looked) and the reading
  of a file that names a folder's design: decided on 2026-12-03. `loop_status` reports the first two in reflow2,
  so its reply differs there.
  **Changed in one point on the owner's word of 2026-12-29:** on a person's own machine `loop_status` says whether the
  file the design was last exported to is behind it, in `exported_file` ([interface 10](10-the-tools-as-a-client-sees-them.md),
  section 11). No file is kept current by itself still, and what the file lacks is not listed.
- **flo2-core does not read a design's pinned designs from export files in a folder, to start** (interface 8,
  section 8). It goes with the point above. **Changed on the owner's word of 2026-12-22:** on a person's own machine it
  reads them, as reflow2 does (built the same day, build 8, step 12; section 1).
- **How the measurement is run.** Some designs on flo2.io belong to other people. The measurement reports counts
  only: how many designs, records and links, and how many faults of each kind. It prints no content of any design,
  no design's name and no person's name. The owner gave the word the same day, and it was run on flo2.io's own
  backup of that morning, so the live server was not touched.

Decided on 2026-12-05, with [detailed design 8](../detailed-design/08-exchange.md):

- **An imported record is not credited to the caller** (choice X1), as in reflow2 0.105.0, whose import writes
  past the list of touched records its credit reads (read from the source). An imported record's authors are the
  ones the file states. Where an acting agent is named, the author links the file holds get that agent beside
  them, as reflow2 does.
- **The rules that run on an import** (choice X2): section 4, rule 3.
- **`export_graph` with a `path`** (choice X3): section 3.

Measured on 2026-12-02 ([the checks](../checks.md), section 10, has every count):

- **No real flo2.io design holds anything the 0.105.0 schema faults.** All 80 designs of that morning's backup
  were exported and checked: no fault, no link with a missing end, no old form converted and no default filled
  in.
- **reflow2 0.105.0 reads back every one of them without loss.** Each export, imported into an empty design and
  exported again, has the same content hash. That is the mark the first check of section 9 has to meet; it is
  not that check, because nothing of flo2-core was run.
- **Four of the 80 export files are over 4 MiB**, the size a hosted request may be (section 5). The largest is
  51 MB.

Decided on 2026-12-02, after the measurement:

- **A design whose export file is over the hosted size is imported from the shell, by a path.** The hosted limit
  is not raised for the move. Decided on 2026-12-03: the smaller designs are moved the same way, so every design
  is moved from the shell by a path. Who runs it on the host is left until there is a program to import into.
- **The measurement is taken again just before designs are moved across**, in the same way, because designs
  change and one was not in the copy that was measured.
- **Hosted, `export_graph` refuses `path`**, in the same words as `import_graph`, so that rule 6 of interface 12
  (hosted, no tool opens a file by a path) does not rest on the gateway alone. reflow2 0.105.0's engine does not
  refuse it (below). A person on flo2.io sees no change, because the gateway already refuses it.

Read from reflow2 0.105.0's source on 2026-12-02, after this document was first written:

- **The content hash of an export made with `stamps` covers the stamps.** They are put into each record before
  the hash is taken. No reflow2 test asserts it; it is read from the code.
- **Hosted, `import_graph` refuses `path`, and `export_graph` does not.** With a `path`, reflow2's engine writes
  the file on the host unless it was started for reading only. On flo2.io the gateway refuses the argument before
  the engine sees it.
- **An import sits inside the one write the call opened.** Every writing tool call opens one unit of work, which
  is committed if the call succeeds and thrown away if it is refused. The import's own batch is a step inside it.
- **Whether an imported record is credited to the caller was only partly established.** By one reading of the
  code an import writes records by a way that does not note them for credit, so they get none; comments elsewhere
  in the source read as if every write is noted. No reflow2 test asserts either. It can be settled by importing a
  file into reflow2 0.105.0 itself and reading the result.

## 9. What a check of this interface would show

For step 4.

- For each real design exported from flo2.io: import it into flo2-core and export it again, and the two files
  have the same content hash.
- A file flo2-core exports is imported by reflow2 0.105.0 with no fault.
- Two exports of an unchanged design are equal byte for byte apart from `taken_at`.
- An export made with `stamps` and one made without have different content hashes, and each file's hash is the
  one worked out again from that file.
- An export made without `words_and_answer_stamps`, of records that hold the two times of 2026-12-17, names
  neither and has the content hash main gave the same records before the times were kept: without `stamps`, and
  with `stamps` on a design written with the clock standing still; each is byte for byte the export of the same
  records in a design that holds neither time. Asked for both, the export carries both names on a record that
  holds both times, only the words time on one that never answered, and is the export with `stamps` alone once
  the two names are taken out; imported into an empty design, both times are the record's again, neither is a
  property, and the next time written there is later than both. A file made with `stamps` alone brings neither.
- An import with one faulty record writes nothing and lists that record.
- A file that holds a record of a type nobody declares, and links at it, is refused with every fault listed, those links
  among them, in reflow2 0.105.0's words. Until 2026-12-26 the import ended at the first such link, with the type
  alone (`crates/exchange/tests/restated_from_reflow2.rs`).
- An import with `check_only` leaves the commit number unchanged.
- An import takes the hidden characters out of a document's texts, at any depth and on links, names the fields and leaves
  the file's own hash to stand; the same document again changes nothing; an id that holds one is a fault, beside every
  other. A check says the same and writes nothing (`crates/exchange/tests/interface_11.rs`).
- An import over a record keeps what it held, with its links, and names it; one brought in as it stands is not named; a
  snapshot the document brings is neither taken twice nor written over (`crates/tools/tests/exchange_handlers.rs`). Into
  an empty design nothing is asked to be kept, and what is stored is the document, its times among it. Fifteen hundred
  records replaced are counted, and ten named (`crates/exchange/tests/interface_11.rs`).
- After an import, opening the design reads no record (read counter), and each of the three conversions has left
  nothing for an open to do.
- An export taken while a batch commits holds either all of that batch or none of it.
- Importing 10,000 records takes a time within the limit set for it, and memory stays within the limit set.
- Hosted, `export_graph` with a `path` is refused in the words `import_graph` uses, and no file is written.

## 10. The names in the code

Every name `exchange` makes public, beside what it belongs to in this document. A test reads this section and
fails when it and the module's public names differ, either way (`crates/host/tests/public_names.rs`; `exchange`
came under it on 2026-12-15). A name that is not here is private to the module. Each name has one path: the
module's files are private, and everything it offers is offered at its top. Changing what `exchange` offers means
changing this table in the same pull request.

| What it belongs to | Names in `exchange` |
|---|---|
| The file (section 2): the document, a record and a link in it | `exchange::ExportDocument`, `exchange::ExportedNode`, `exchange::ExportedEdge` |
| Who a file says a record or a link was last written for, and the export told to say it (section 3, rule 4; added 2027-01-01) | `exchange::WrittenFor`, `exchange::name_last_writers` |
| The file's `taken_at` and `stamp` fields, and the program a stamp names | `exchange::TakenAt`, `exchange::Stamp`, `exchange::WrittenBy` |
| The format version flo2-core reads and writes (section 2, `stamp`) | `exchange::READS_AND_WRITES_AS` |
| Reading a file's text or a sent document, and writing one out | `exchange::ExportDocument::from_text`, `exchange::ExportDocument::from_object`, `exchange::ExportDocument::to_file_text`, `exchange::ExportDocument::to_value` |
| The files of a design laid out as one for each record and link, taken in one at a time and made into the document (section 1; added 2026-12-22, build 8, step 12) | `exchange::ItemLayout`, `exchange::ItemLayout::name`, `exchange::ItemLayout::add`, `exchange::ItemLayout::document` |
| The content hash: worked out, read, and checked against the file's own (sections 2 and 3) | `exchange::ExportDocument::compute_content_hash`, `exchange::ExportDocument::effective_content_hash`, `exchange::ExportDocument::hash_without_times`, `exchange::ExportDocument::verify_content_hash` |
| A file with no stamp, and chaining `prev_content_hash` from the file it replaces (section 3) | `exchange::ExportDocument::is_unstamped`, `exchange::ExportDocument::chain_after` |
| The version of the schema the design is under, said in the stamp (section 3; added 2026-12-31) | `exchange::ExportDocument::under_version` |
| An export (section 3), and the export with `stamps` that also carries the two times reflow2 0.105.0 does not know (rule 4; added 2026-12-17) | `exchange::export`, `exchange::export_with_words_and_answers` |
| A design's content fingerprint, worked out from a read view as from an export of it without times (section 1; added 2026-12-22) | `exchange::fingerprint`, `exchange::Fingerprint` |
| An import and its arguments (section 4) | `exchange::import`, `exchange::ImportOptions` |
| The whole of an import but opening its batch and committing it: a document read into an import batch the caller opened, handed over as `graph`'s trait `ImportWriter` (added 2026-12-26) | `exchange::import_into_batch` |
| An import that asks first (added 2026-12-28): one function is asked of the design as the batch found it, before the document is read into it, and an error from it ends the import with nothing written. With it goes the function that keeps what is replaced | `exchange::import_asking`, `exchange::Asks` |
| The report (section 4, rule 6): what was written, what a check would write, the count of reasoning steps | `exchange::ImportReport`, `exchange::WouldWrite`, `exchange::ReasoningSteps` |
| The third one-time conversion's part of the report (section 4, rule 4), and its line for a person | `exchange::TwinRepairs`, `exchange::TwinRepairs::is_empty`, `exchange::TwinRepairs::total`, `exchange::TwinRepairs::summary` |
| What was taken out of a document's texts in hidden characters (section 4, rule 7; until 2026-12-23 the ask that said what it held) | `exchange::HiddenCharacters` |
| What an import replaced, and where it is kept (section 4, rule 11; added 2026-12-23): the function handed in that keeps it, what it answers for one record, and the report's part | `exchange::KeepEarlier`, `exchange::EarlierContent`, `exchange::PriorStatePreserved`, `exchange::KeptRecord`, `exchange::LostRecord` |
| The table of which stored values settle intent, handed in (section 4, rule 8) | `exchange::SettleRule`, `exchange::SettleWhen` |
| Two exports joined (section 6a; added 2026-12-29): what is asked, which side an answer takes, and what came of it | `exchange::merge`, `exchange::Merged`, `exchange::Conflict`, `exchange::Side`, `exchange::Side::named` |
| A failure (section 5) | `exchange::ExchangeError` |

## 11. How each function is called

Every public function the section above lists, and every function of a trait it lists, written as it is called: what
it is given, in order, and what it answers. A test reads this section and fails when it and the code differ, either
way (`crates/host/tests/public_names.rs`; added 2026-12-16). Changing how a function is called means changing its
line here in the same pull request.

```text
exchange::ExportDocument::chain_after(&mut self, predecessor: &ExportDocument)
exchange::ExportDocument::compute_content_hash(&self) -> String
exchange::ExportDocument::effective_content_hash(&self) -> String
exchange::ExportDocument::from_object(object: serde_json::Map<String, serde_json::Value>) -> Result<ExportDocument, serde_json::Error>
exchange::ExportDocument::from_text(text: &str) -> Result<ExportDocument, serde_json::Error>
exchange::ExportDocument::hash_without_times(self) -> String
exchange::ExportDocument::is_unstamped(&self) -> bool
exchange::ExportDocument::to_file_text(&self) -> Result<String, serde_json::Error>
exchange::ExportDocument::to_value(&self) -> Result<serde_json::Value, serde_json::Error>
exchange::ExportDocument::under_version(&mut self, version: u32)
exchange::ExportDocument::verify_content_hash(&self) -> Option<bool>
exchange::ItemLayout::add(&mut self, place: &str, content: &[u8]) -> Result<(), String>
exchange::ItemLayout::document(self) -> Result<ExportDocument, String>
exchange::ItemLayout::name(&mut self, stamp: &[u8]) -> Result<(), serde_json::Error>
exchange::TwinRepairs::is_empty(&self) -> bool
exchange::TwinRepairs::summary(&self) -> Option<String>
exchange::TwinRepairs::total(&self) -> usize
exchange::Side::named(name: &str) -> Option<Self>
exchange::export(view: &impl Reader, graph_id: &str, stamps: bool) -> Result<ExportDocument, ExchangeError>
exchange::export_with_words_and_answers(view: &impl Reader, graph_id: &str) -> Result<ExportDocument, ExchangeError>
exchange::fingerprint(view: &impl Reader, graph_id: &str) -> Result<Fingerprint, ExchangeError>
exchange::import(design: &Design, doc: &ExportDocument, options: ImportOptions, settling: &[SettleRule], keep: &mut KeepEarlier<'_>, facts: WriterFacts, wait: Duration) -> Result<ImportReport, ExchangeError>
exchange::import_asking(design: &Design, doc: &ExportDocument, options: ImportOptions, settling: &[SettleRule], asks: Asks<'_>, facts: WriterFacts, wait: Duration) -> Result<ImportReport, ExchangeError>
exchange::import_into_batch(design_id: &str, base: &dyn Reader, batch: &mut dyn ImportWriter, doc: &ExportDocument, options: &ImportOptions, settling: &[SettleRule], keep: &mut KeepEarlier<'_>) -> Result<ImportReport, ExchangeError>
exchange::merge(base: &ExportDocument, ours: &ExportDocument, theirs: &ExportDocument, decided: &BTreeMap<String, Side>) -> Result<Merged, String>
exchange::name_last_writers(view: &impl Reader, document: &mut ExportDocument) -> Result<(), ExchangeError>
```
