# Detailed design 2: `schema`

**Status: agreed by the owner on 2026-12-05** ("I agree with all 6", to every recommendation of section 4 and the
change of section 9). It is the second of the thirteen detailed designs
([the order](README.md)). It says how `schema` keeps [interface 2 (schema)](../interfaces/02-schema.md).

**Built:** `schema` holds code, since build 1 of 8.

It is built on interface 2; on the `schema` entry of the [module list](../modules.md); and on reflow2 0.105.0's
`foundation/core/schema.rs` and `value.rs`, its `src/schema.rs` (which builds the schema in), `nodes.rs` (type names
as constants) and `dates.rs` (calendar arithmetic), all read as source.

## 1. What `schema` is for

It says what the 28 record types and 71 link types are, and checks one record or link against them. It also
defines a property's value and the calendar arithmetic on dates. It reads no design and uses no module.

- **Provides:** [interface 2](../interfaces/02-schema.md), to `graph`, `kinds`, `checks`, `exchange` and `tools`.
- **Uses:** nothing.

## 2. Its parts

One crate, `schema`.

| File | Holds |
|---|---|
| `files/*.yaml` | the 11 schema files, copied unchanged from reflow2 0.105.0 (decided 2026-12-02) |
| `lib.rs` | `the_schema()`, which hands every caller the one schema of the program; the public types |
| `load.rs` | the versions of the schema the program knows, each with its files (section 3); reads the 11 files, joins them, checks they agree, and builds the lookup tables of section 3 |
| `said_otherwise.rs` | flo2-core's words where a description names a tool or a skill it does not keep, or promises what it does not work out (since 2026-12-22; interface 10, section 8): one table of edits, each with every place it is made, reflow2's words and flo2-core's, put in as the files are read, so the files stay as copied; and a second, `OWN_NAME`, where a description calls the program by its name (since 2026-12-23) |
| `check.rs` | the three checks (a record, a link, one value) |
| `hints.rs` | what a check says beyond yes or no, held once for every module that checks: a whole number widened where a number is declared, the properties that name a record, what a refused link should have been, the link types modelled for a pair (build 5 step 7: before it, `graph`, `kinds` and `exchange` held copies) |
| `describe.rs` | the data `describe_schema` replies with |
| `value.rs` | the value of a property, and how one is read from stored bytes: by hand, since build 5 step 11 (below the choices) |
| `dates.rs` | calendar arithmetic on the dates a property holds |
| `fnv.rs` | the hash an id is made with, held once (decided 2026-12-14: before it, `checks` and `kinds` held copies) |
| `names.rs` | the type names the code uses, as constants (choice S5) |

The public types:

| Type | What it is |
|---|---|
| `Schema` | the whole schema: name, version, every type, the lookup tables. Built once, never changed |
| `RecordType`, `LinkType` | one type's definition, as interface 2 section 3 lists it |
| `PropertyDef` | one property: its kind of value, required, indexed, full-text, empty allowed, default, allowed values or range, description, names another record, paired with a link |
| `CheckReport` | what a check answers: every refusal in the fixed order, the undeclared properties, and the properties with defaults filled in |
| `Refusal` | one refusal: the type, the property and the reason, with reflow2's words |
| `Value` | the value of a property (section 3) |
| `TypeCode` | a short fixed-length code for each type (choice S3) |

```mermaid
flowchart LR
  files["11 schema files, built into the program"]
  load["load.rs: read, join, check they agree, build tables"]
  schema["the one Schema, made at start"]
  check["check.rs: a record, a link, one value"]
  describe["describe.rs: describe_schema's data"]
  users["graph, kinds, checks, exchange, tools"]
  files --> load --> schema
  schema --> check
  schema --> describe
  users -- "asks" --> schema
  users -- "checks" --> check
```

## 3. How each ask is carried out

### Making the schema

The 11 files are built into the program, as reflow2 does. They are read once, when the program starts, by `host`
calling `the_schema()` before anything else; every later call gets the same copy, with no lock. reflow2 measured
this read at 41.3 ms and moved it to once per process for that reason (its own record of the change). If the files
do not read, or disagree with each other, the program does not start (interface 2, section 5). A test reads them in
every build, so a broken file never reaches a release.

When the schema is made it also builds each type's code and the same table the other way round, from a code to its
type's name and whether that is a record type (added 2026-12-15): `graph` reads a code out of every key and asks for
the name, and no longer keeps that table itself.

While reading, `load.rs` builds the tables every later ask uses, so no ask walks the files:

- the type name to its definition, for record types and for link types;
- for each record type: its required properties, its defaults, its indexed properties, its full-text properties;
- the paired links, and the full-text mark (a short text that changes when any full-text property is added or
  dropped);
- the code of each type (choice S3).

### The versions of the schema

Decided by the owner on 2026-12-17: a design's schema version moves only when its owner says so. Built on 2026-12-22
(build 8, step 6), as far as one version needs it.

- **Each design says which version it is written under.** It takes the program's newest when it is made, and `graph`
  keeps it ([detailed design 3](03-graph.md), choice G4). No commit, import or open changes it.
- **The program holds every version it knows as data, named in one place:** `VERSIONS` in `load.rs`, each version's
  number beside its files, oldest first. `the_schema()` is the last. `Schema::versions_known` gives every number
  listed. The program does not start when a version's files give another number than the list, or when the list is out
  of order. There is one version today, 1, reflow2 0.105.0's.
- **A design under a version not listed is not opened** (detailed design 3, "Opening a design").
- **A type is deprecated and never removed, and an old record is never relabelled.** A later version may add a type or
  a property, or say of one that nothing new should use it. It drops none, and it gives a record already written no
  other type or meaning.

Nothing yet lets an owner move a design, because there is no second version to move one to. It comes with the first
new version, which is added to `VERSIONS` only together with answers to these:

1. how `graph` is handed the version a design is written under, where today every design is handed the newest: `tools`
   learns it from the store before it puts the design together;
2. how the owner gives the word, and what shows it was the owner's: an argument of a kept tool, or the shell. Further
   tools are kept to a minimum;
3. what moving writes: the version alone, or also what the new version asks of a record already there; and whether a
   move can be taken back;
4. what an export's stamp says: today the program's version, which is every design's; then the design's own;
5. what a design in a hub does with a member under another version;
6. how reflow2, which knows one version, reads a file from a design under a later one.

No way of reading old records under a newer version is part of the decision.

### The asks about the types

Each is a lookup in a table made at start. "Not known" is an answer, not a failure (interface 2, rule 5).

### The three checks

`check_record(type, properties)`:

1. If the type is not known, the report has one refusal: the type is not known.
2. Each missing property that has a default gets it.
3. Each required property still missing is a refusal, in property-name order.
4. Each value is checked against its property's definition (kind of value, allowed values or range, empty
   allowed), in property-name order. A value that does not fit is a refusal.
5. Each property the type does not declare is named, not refused, and kept.

`check_link` does the same for a link's properties, and before them checks the record types at both ends against
the link type's ends ("any" is allowed, and where the type is left open on purpose), and whether a record may be
linked to itself. The link to itself is looked for first, as reflow2 0.105.0 does, so a link refused for both gives
reflow2's first refusal (settled 2026-12-15). `check_value` is step 4 alone, for one property.

The words of each refusal are reflow2 0.105.0's, so a refused tool call reads the same (interface 2, rule 3).

### The value of a property

As reflow2: nothing, true or false, a whole number, a number, text, a list of values, or a map from names to
values. One change (choice S4): a map keeps its names in sorted order, and so does the set of a record's
properties, which reflow2 also keeps in a hash map.

### Calendar arithmetic

reflow2's `dates.rs`, kept as it is: reading a date written as text, and the arithmetic the kept checks and
searches use. `graph` hands it on with a record's values (decided 2026-12-03).

### The hash an id is made with

reflow2's `nodes::fnv1a`, the 64-bit FNV-1a hash, kept as it is. A finding's id, the id of the change event an
acceptance makes for itself, and a drift event's id are each a prefix and this hash of what the record is about,
so the same thing found twice is one record. `graph` hands it on the same way (decided 2026-12-14). `host` keeps a
copy of its own for the id of a new design, because it may use neither `schema` nor `graph`.

## 4. Choices

| # | Choice | Ways it could go | Recommendation | Why |
|---|---|---|---|---|
| S1 | When the files are read | each time a design opens (reflow2 until it was measured); once at start; turned into Rust data when the program is built | **Once at start, as reflow2 does today**, with a test that reads them in every build | 41 ms once per process is nothing beside a design's open; turning them into Rust data at build time adds a build step to save it |
| S2 | The YAML reader | the one reflow2 uses (`serde_yaml_ng`, chosen on the owner's word of 2026-09-14 when the old one was left unmaintained); another | **The same as reflow2, at its latest release** | The files are reflow2's, unchanged; reading them with the same reader is what keeps the answers the same |
| S3 | A short code for each type | none: types are named in full wherever they are stored; `graph` keeps its own table of codes in each design; `schema` gives each type a code made from its name | **`schema` gives each type an 8-byte code made from a hash of its name, and refuses to start if two codes collide** | `store` tunes RocksDB for keys whose first part has a fixed length (its choice C5, agreed 2026-12-04), and a type's name has none. A code made from the name is the same in every design and every build, needs no table kept in the design, and does not change when a later schema adds a type. Whether and how `graph` puts it in a key is `graph`'s design |
| S4 | The order of names in a record's properties and in a map value | any order (reflow2 keeps both in a hash map, so the order varies from one write to the next); sorted | **Sorted** | The same record then stores and exports as the same bytes every time, which the export's content hash relies on. It stays one MessagePack map, as decided on 2026-12-02 |
| S5 | The type names the code uses | written by hand where they are used (reflow2's `nodes.rs`); constants in `schema` | **Constants in `names.rs`, with a test that each one names a type the files declare, and a test that no module's source writes a declared name out as a literal** | A name that drifts from the files then fails a test, not a write at run time. Until 2026-12-14 only `schema`'s own test used the constants and the modules wrote the names out, about 1,030 times; since then a module's source takes each name from the table (`use schema::names;`), and the second test fails on one written out. The same test fails on a constant of a module's own whose whole value is one of the table's, so each type has one name in the code: `kinds` (40) and `exchange` (4) kept such constants until 2026-12-15. Code built only for tests, and the `tests/` and `examples/` folders, may write a name out |
| S6 | What is not carried | — | **The ways to add a type or swap the schema while running, the matching and extraction settings' asks, and the summary text written for a model** | None is used by a kept tool (interface 2, section 6). reflow2 uses the summary text only in its own tests. The settings stay in the files as data, unchanged |

**Set by measurement (build 5, step 11, 2026-12-15): a value is read by hand.** reflow2's value is read by serde's
derived reading of an enum whose variants carry no tag: it keeps a copy of each value, tries the variants in
order, and writes the words of an error for each one that does not fit, so a text value pays for two errors
before it is read as text. Every property of every record and link a tool reads comes through it. Sampled on a
design of the everyday size, about half the time of `detect_gaps` and `loop_status` went there. The reading is
now written out in `value.rs`: one pass, no error on the way. It gives what the derived reading gave, input for
input, from MessagePack, JSON and YAML, including where the derived reading refused; and it takes at most two
thirds of the derived reading's time on a record's properties (measured: a little over a third). `crates/schema/tests/decoding_a_value.rs` holds both.

## 5. Failures

| Failure | When | What happens |
|---|---|---|
| The files do not read, disagree (a link type names a record type that does not exist), or hold a key that nothing reads | start | the program does not start, and says which file and what |
| Two type codes collide | start | the program does not start, and names both types (S3) |
| A listed version's files give another number, or the versions are out of order | start | the program does not start, and says which file and both numbers, or the list |

No ask fails after start. A check that refuses is an answer, not a failure.

## 6. Threads, memory and disk

- The schema is read by every thread at once, with no lock: it never changes after start.
- It is held once for the program, whatever the number of open designs. Its size is about that of the 11 files.
- It reads no file at run time: the files are built in.
- A check allocates only its report. The lookups it uses were made at start.

## 7. What comes from reflow2 0.105.0

| reflow2 | Here |
|---|---|
| the 11 files under `schema/` | copied unchanged |
| `src/schema.rs`: the files built in and read once | kept |
| `foundation/core/schema.rs`: the types, the checks of a record and a link, the indexed and full-text lists, the full-text mark | kept, with the two checks of each kind made one check that returns every refusal (interface 2, section 6) |
| `foundation/core/schema.rs`: adding a type or a property while running, merging a schema after start, the summary text for a model | not kept (S6) |
| `foundation/core/value.rs` | kept, with a map's names sorted (S4); read from stored bytes by hand and not by serde's derived reading (build 5, step 11) |
| `foundation/core/error.rs`: one error type for everything | not kept: `schema` has the two failures of section 5 |
| `nodes.rs`: type names and a small property builder | the names kept as constants (S5); the builder goes with the code that uses it |
| `dates.rs` | kept |
| `graph.rs` (`widen_ints_for_float_props`, `declared_node_refs`, `declared_edge_node_refs`), `artifact.rs` (`realizes_target_hint`), `narrowing.rs` (`named_replacement`, `verifies_target_hint`, `modelled_fits`) | `hints.rs`, read by `graph`, `kinds`, `exchange` and `checks` (build 5 step 7) |
| `schema/derived/*.yaml` | not here: they are not among the 11. One is read by reflow2's derived-relation code, the other only by a test |

## 8. Tests

**The planned check for interface 2**, as its section 8 lists:

- the schema built from the files has 28 record types and 71 link types, and the described schema equals reflow2
  0.105.0's;
- each kind of refusal is raised, several at once come back together, in the same order every time;
- a missing property with a default is filled in and is not a refusal;
- an undeclared property is accepted and named;
- for every record and link of a real exported design, the check's answer equals reflow2 0.105.0's.

**Tests of this design's own choices:**

- the files read in every build (S1);
- a key that nothing reads is refused at every level of a file (`load.rs`,
  `a_key_that_nothing_reads_is_refused_wherever_it_stands_and_is_named`, added 2026-12-27);
- the newest version listed is the schema and names every version listed, and a list that disagrees with its files or
  is out of order makes none (`load.rs`,
  `the_newest_version_listed_is_the_schema_and_it_names_every_version_listed`);
- an edit of `OWN_NAME` changes the name and nothing else;
- each edit of `said_otherwise.rs` finds reflow2's words once in every place it names and in no other, no edit undoes
  another, nothing else of the schema changes, and each description said otherwise is read back into reflow2's words
  (its own tests), which is how the described schema is compared with reflow2's; that no description names a tool or
  a skill not served is held by `crates/tools/tests/names_only_served.rs`;
- no two types have the same code, and a type's code is the same in two builds (S3);
- a record with the same values stores as the same bytes whatever order its map was built in (S4);
- every constant in `names.rs` names a declared type (S5);
- each smaller ask that only the modules above made of it until 2026-12-23: what a value is, a type by its code, the
  records a definition's properties name, how a link type is read (`crates/schema/tests/the_smaller_asks.rs`);
- no module's source writes a declared type name as a literal (S5; `crates/host/tests/type_names.rs`, which reads every
  module and so sits with the other checks that do).

## 9. Changes this asks of interface 2

One, made on the owner's word of 2026-12-05 with choice S3: interface 2's section 3 gains the ask "the code of a
type", and its section 4 a rule that the code is the same in every build. It is new and changes nothing already
written.

## 10. Left for the owner

Nothing. The owner ruled on 2026-12-05 and took each recommendation:

1. **S1:** read the files once at start, with a test in every build.
2. **S2:** the same YAML reader as reflow2, at its latest release.
3. **S3:** an 8-byte code for each type, made from its name, and the ask added to interface 2.
4. **S4:** a record's properties and a map's names kept in sorted order.
5. **S5:** the type names the code uses as checked constants.
6. **S6:** what is not carried.
