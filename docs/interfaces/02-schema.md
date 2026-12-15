# Interface 2: schema

**Status: proposed on 2026-12-02. Not agreed by the owner yet, except the points in section 7 that the owner
settled on 2026-12-02.** It is one of the interface documents that section 4 of the [module list](../modules.md)
calls for. It says what `schema` offers the modules that use it. No code exists.

It is built on [reflow2 as found](../reflow2-as-found.md), section 2.

## 1. The sides

| Side | Module | What it uses the schema for |
|---|---|---|
| Provides | `schema` | says what the record types and link types are, and checks one record or link against them |
| Uses | `graph` | checks every ordinary write; learns which properties are indexed and which links are paired with a property |
| Uses | `kinds` | reads a kind's allowed values and property definitions |
| Uses | `checks` | reads which types exist and how a link is meant to be read |
| Uses | `exchange` | checks what an import carries, and lists every fault it finds |
| Uses | `tools` | builds the reply of `describe_schema` |

`schema` uses no module and reads no design. Everything it is asked about is handed to it in the ask.

```mermaid
flowchart LR
  gr["graph"] -- "check this record; check this link" --> schema["schema"]
  kinds["kinds"] -- "definition of a type" --> schema
  checks["checks"] -- "which types exist; how a link reads" --> schema
  exchange["exchange"] -- "check, to report" --> schema
  tools["tools"] -- "the schema, described" --> schema
  schema -- "definitions, refusals, names" --> gr
```

## 2. What the schema is

- **28 record types and 71 link types, from 11 files built into the program.** The files are a copy of the ones
  reflow2 0.105.0 carries, taken unchanged. That is what keeps `describe_schema`'s reply and what an import accepts
  the same as reflow2's. A later change to reflow2's schema is brought across on purpose, as a recorded change.
- **One schema for a build of the program.** It is made once when the program starts and never changes while it
  runs. Every open design shares the one copy, and no lock guards it.
- It has a **version number**, read from the files.

## 3. What crosses

### Asks about the types

| Ask | Given | Answer |
|---|---|---|
| The schema's name and version | nothing | both |
| The record types | nothing | their names, sorted |
| The link types | nothing | their names, sorted |
| One record type | its name | its definition, or "not known" |
| One link type | its name | its definition, or "not known" |
| The indexed properties of a record type | its name | their names |
| The full-text properties of a record type | its name | their names |
| The full-text mark | nothing | a short text that changes whenever any full-text property is added or dropped |
| The paired links | nothing | every case where a property and a link are two copies of one relation, and which copy rules |
| The schema, described | nothing | the data `describe_schema` replies with |
| The code of a type | a record or link type's name | an 8-byte code made from the name, or "not known" (added 2026-12-05) |
| The type of a code | an 8-byte code, and whether a record type or a link type is meant | the name of the type with that code, or "not known": the ask above, the other way round, so that a module reading a code out of a key needs no table of its own (added 2026-12-15) |

**A record type's definition** holds, for each property: the kind of value (text, whole number, number, true or
false, date and time, one of a fixed list, list of text); whether it is required, indexed, full-text, allowed to
be empty; its default; its allowed values or range; its description; whether it names another record; and whether
it is paired with a link. It also holds the notes that tell this type from ones it is confused with, and the
names other fields use for it.

**A link type's definition** holds: the record types allowed at each end ("any" is allowed); its properties, as
above; whether it may link a record to itself; where it is left open on purpose; how it is read; the family of
reasoning it belongs to; and the names other fields use for it.

### Asks to check something

| Ask | Given | Answer |
|---|---|---|
| Check a record | its type and its properties | the refusals; the names of properties the type does not declare; and the properties with each missing one that has a default filled in |
| Check a link | its type, the types at both ends, its properties | the same three things |
| Check one value | a type, a property name, a value | a refusal, or none |

A check answers with **every** refusal it finds, in a fixed order: required properties that are missing first,
then each value, by property name. An answer with no refusals means the write may go ahead. A default is filled in
before the check, so a missing property that has a default is not a refusal, and what is stored carries the
default. A property the type does not declare is never a refusal: it is accepted, kept, and named in the answer
so the caller can report it.

### The value of a property

A property's value is one of: nothing, true or false, a whole number, a number, text, a list of values, or a map
from names to values. This definition lives in `schema`. `graph` hands it on as part of a record, so a module
that uses `graph` and not `schema` still reads values.

Calendar arithmetic on the dates a property holds is defined beside it and handed on the same way, so a module
that may use `graph` and not `schema`, such as `search`, still reaches it (decided on 2026-12-03).

The hash an id is made with (reflow2's 64-bit FNV-1a) is defined beside it too and handed on the same way
(decided on 2026-12-14), so every module that makes an id from what a record is about uses the one function.

## 4. Rules that hold

1. **Reading is never checked.** A record or link already in a design is returned as it is stored, whatever today's
   schema says about it. Only a write is checked.
2. **An ordinary write is refused if a check refuses it. An import batch can keep what a check faults, when
   `exchange` asks it to.** `exchange` runs the same checks on everything an import carries and lists every fault.
   The tool `import_graph` does not ask: it behaves as reflow2 0.105.0 does and refuses the whole import. The
   other way, "keep everything", is for moving a design across from the shell, and is built only if a real
   flo2.io design needs it (interface 11, section 8). The measurement of 2026-12-02 found none that does, so it
   is not built. Reworded on 2026-12-02, on the owner's word.
3. **A refusal names the type, the property and the reason.** A write that is refused tells the caller the first
   refusal in the fixed order, in reflow2's words, as reflow2 does. Which refusals an acceptance check reads is
   settled in step 4.
4. **The schema cannot be changed while the program runs.** There is no ask that adds a type or a property.
5. **Asking about a type that is not known is not a failure.** The answer is "not known", and the asker decides
   what that means.
6. **A type's code is the same in every design and every build, and no two types share one.** It is made from the
   type's name alone, so a later schema that adds a type changes no other type's code. The program does not
   start if two codes collide (added on the owner's word of 2026-12-05, detailed design 2, choice S3).

## 5. Failures

One, and only when the program starts: the built-in files do not read as a schema, or disagree with each other (a
link type names a record type that does not exist). The program does not start. This is a fault in the build, not
in any design.

## 6. Different from reflow2 0.105.0

| In reflow2 | Here | Why |
|---|---|---|
| The storage engine holds the schema and checks each write | `graph` asks `schema`; `store` knows no schema | section 1 of reflow2 as found: one type holds most of the library |
| Two functions: one for a write, which stops at the first refusal, and one for rechecking stored data, which returns them all | one check that returns them all; `graph` refuses a write with the first | one rule with one reader; what the caller of a tool sees does not change |
| The schema of an open design can be swapped (a test helper), and types can be added while running (unused outside the foundation) | neither exists | nothing a kept tool does needs it; a fixed schema needs no lock |
| One error type covers schema, storage, queries and more | each interface names its own failures | a module cannot return a failure it has no way to cause |
| The files carry settings for matching and extracting that came with the storage library reflow2 absorbed | they are read and kept as data, and no ask offers them | the files stay unchanged; no kept tool reads these settings |

## 7. Decided by the owner, and not decided

Decided on 2026-12-02:

- **Where the schema files live.** The 11 files are copied into flo2-core at 0.105.0, which is the baseline. A
  later reflow2 schema change is brought across on purpose. The other way, one source shared with reflow2, would
  tie the two projects' releases together. Two copies can drift apart; that is accepted, because the drift shows
  when the files are compared.
- **Where the value of a property is defined.** In `schema`, handed on by `graph`. The other way was a fourteenth
  small crate for the few definitions several modules share. Calendar arithmetic goes the same way (decided on
  2026-12-03).
- **What an import does with what a check faults.** `import_graph` behaves as reflow2 0.105.0 does (rule 2).
  Whether "keep everything" is built waited on a measurement of the real flo2.io designs. It was run on
  2026-12-02 and found nothing the schema faults, so it is not built (interface 11, section 8).
- **How a property's value is stored, and which kinds of value are indexed.** reflow2's way is kept: a record's
  properties are stored as one MessagePack map, and only text, whole-number and true-or-false values are
  indexed. It is changed only if a measurement asks for it. The step-back look found this and no document
  spoke to it ([the checks](../checks.md), section 8, row 11).

Decided on 2026-12-05, with [detailed design 2](../detailed-design/02-schema.md):

- **A short code for each type.** `schema` gives every record and link type an 8-byte code made from a hash of its
  name, so `store` can be tuned for keys whose first part has a fixed length. Whether and how `graph` puts the code
  in a key is `graph`'s design.
- **The order of names in a record's properties and in a map value** is sorted, so the same record always stores
  and exports as the same bytes.

Not decided:

- **The exact reply of `describe_schema`.** It belongs to the outward interface document for the tools.
- **Which refusal words are fixed** by acceptance checks (step 4).

## 8. What a check of this interface would show

For step 4.

- The schema built from the files has 28 record types and 71 link types, and the described schema equals reflow2
  0.105.0's for the same files.
- Each kind of refusal (a required property missing, a value of the wrong kind, a value outside the allowed list,
  an end type a link does not allow, a link from a record to itself where that is not allowed) is raised, and
  several at once come back together, in the same order every time.
- A missing property that has a default is filled in and is not a refusal.
- An undeclared property is accepted and named.
- For every record and link of a real exported design, the check's answer equals reflow2 0.105.0's.
