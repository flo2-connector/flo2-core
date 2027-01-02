# Interface 20: a design in SysML

**Status: the module `sysml` and what it may use, the table of section 3, and the three rules under it were agreed by the
owner on 2027-01-01. What this document says beyond that is not agreed yet.** It is the interface document of the
seventeenth module of the [module list](../modules.md). It says what `sysml` is asked, what it answers, and which record and
link of a design becomes what in SysML.

**Built:** `sysml` holds code, since build 8 of 8.

SysML is the language many engineers draw and write a system in. Its second version has a written form, which other programs
read. A design goes out in it to be handed to somebody who works that way. It is a hand-over and not a backup: nothing here
reads the text back, and a design's own file ([interface 11](11-the-import-and-export-file.md)) is the one that loses
nothing. A model somebody else wrote is brought in by an agent that follows the skill bring-in-a-sysml-model
([interface 16](16-the-skill-texts.md)). [Detailed design 17](../detailed-design/17-sysml.md) says how the text is made.

## 1. The sides

| Side | Module | What it does at this boundary |
|---|---|---|
| Provides | `sysml` | a design as SysML version 2 text, with a report of what the text does not hold |
| Uses | `tools` | the handler of `export_graph` asks for it when the call says `format` `sysml`, writes the file where one is asked for, and hands the report on |

`sysml` itself uses `graph` (the read asks of a view, [interface 3](03-read-view-and-write-batch.md)), `schema` (the names of
the types, and which there are, [interface 2](02-schema.md)), `views` (whether a record is withdrawn, [interface
14](14-derived-results.md)) and `kinds` (the formula of a kept calculation, [interface 13](13-what-a-kind-offers.md)). No
other module uses it. A flo2-core built without it serves the same tools, and refuses that one `format`.

## 2. What crosses

| Ask | Given | Answer |
|---|---|---|
| The design in SysML | a read view and its kept results; what the design is called, for one that holds no Project | the text, and the report; or why nothing was made (section 5) |

The report says, each with its first few ids:

- how many records and how many links the design holds and how many of each the text holds, and for every other one, by its
  type, why it was left out;
- the fields of what was written whose values are not in the text, by type, with how many held one;
- what was written in another form than the design has it;
- the records whose words, which are in the text, hold a person's name or id.

## 3. Which record and link becomes what

Everything is in one package, the design's Project. In it is a package for each kind of thing. Each element has the record's
id as its short name, by which everything in the text refers to it, and the record's name.

| Record | In SysML |
|---|---|
| Project | the package that holds everything |
| Requirement | `requirement`, inside the one it is a piece of; its status as the standard's `StatusInfo` |
| Constraint | `requirement`, with its limit as a rule to check where the standard has the unit, and as words always |
| DesignRule that binds a part, a function or a join; EnvironmentRule | `requirement` |
| Interface | `port def`; a `port` on each part that offers it, and its conjugate on each that uses it |
| Capability | `action` |
| Flow | `action`, with a step for each function in it, in their order |
| Component | `part`, inside the one that holds it |
| Resource | `ref part` |
| Environment; Actor | `part` |
| Verification | `verification`, with its method as the nearest of the standard's four |
| Decision that is accepted | `Rationale` about what it governs |
| Question that is open | `Issue` about what it asks about |
| Risk that is open | `Risk` about what it puts at risk |
| TemporalFact that is a part's measured value, in a unit the standard has | an `attribute` of the part |
| Artifact that keeps the calculation a limit came from | `Rationale` about the limit |

| Link | In SysML |
|---|---|
| CONTAINS, DECOMPOSES | one inside the other; a second holder as a dependency |
| SATISFIES | `satisfy`, by the first rule below; otherwise a dependency that says how far |
| COMPLIES_WITH | `satisfy` when it was shown, otherwise the dependency "is said to follow" |
| VERIFIES | `verify`, or the check's `subject`; in part, the dependency "checks in part" |
| CONSTRAINS | `allocate`, with the share as an attribute; of a rule, the dependency "binds" |
| ALLOCATED_TO | `allocate` |
| PROVIDES, CONSUMES | the ports, and an `interface` between each part that offers and each that uses; a part that does both has the port of what it offers, and its use goes as a dependency |
| PART_OF_FLOW | the flow's steps, and which comes first |
| INTERACTS_WITH | `perform` where it says so, otherwise a dependency named for what they do |
| VIOLATES_RULE that still stands | `Issue` about what goes against the rule |
| CAUSES, TRIGGERS between parts and functions | the standard's `causation` |
| DEPENDS_ON, REQUIRES_RESOURCE, OPERATES_IN, IMPOSES, PERFORMED_IN, PUTS_TOGETHER, CLOSES, RISKS, GOVERNED_BY | a dependency named in plain words, or what a note is about |

Every other type stays behind: people, files, findings and dated facts, the design's history and plan, releases, scores, and
the steps of an argument. So does a record that is dropped, withdrawn or over, and a link one of whose ends stayed behind.

Three rules, agreed by the owner on 2027-01-01:

1. **Only what the design says is met in full is written as satisfied.** What meets a need in part, or is not made yet, is a
   dependency that says so.
2. **People's records stay out of the file**, and the report says so.
3. **What SysML cannot hold is left out and counted in the report.** No note of flo2-core's own making is put in its place.

## 4. Rules that hold

1. **Every record and every link is counted once**: in the text, or in the report with a reason. A test holds this for every
   type of the schema.
2. **The same design gives the same text**, byte for byte. Nothing in it says when it was made.
3. **The text is valid SysML version 2**, which the standard's own reference software is asked before this module changes
   what it writes (detailed design 17, section 5).
4. **It writes nothing into the design and opens no file.**
5. **It keeps nothing between calls.**
6. **Words stay words.** No name or text of a design can end its quotes or its comment, or be taken for another element.

## 5. Failures

| Failure | When | What it carries |
|---|---|---|
| The design could not be read, or the call was stopped | any read | `graph`'s own error; no part of a text |
| Whether a record is withdrawn could not be worked out | the kept results | `views`' own error; no part of a text |

## 6. Different from reflow2 0.105.0

reflow2 has no SysML.

## 7. Decided by the owner, and not decided

Decided on 2027-01-01: the module, what it may use, that `tools` alone uses it and flo2-core can be built without it; the
table of section 3 and the three rules under it; that the second version of SysML is the only one, and that a design goes
out by hand-over, with no promise that what comes back is what went.

Not decided: what this document says beyond that.

## 8. The names in the code

Every name `sysml` makes public, beside what it belongs to in this document. A test reads this section and fails when it and
the module's public names differ, either way (`crates/host/tests/public_names.rs`). A name that is not here is private to the
module.

| What it belongs to | Names in `sysml` |
|---|---|
| The ask of section 2, its answer and its failures | `sysml::translate`, `sysml::Translated`, `sysml::NotTranslated` |
| The report: how many of the records and of the links went, a row of it, and a field that stayed behind | `sysml::Report`, `sysml::Tally`, `sysml::Row`, `sysml::FieldLeftOut` |

## 9. How each function is called

Every public function the section above lists, written as it is called: what it is given, in order, and what it answers. A
test reads this section and fails when it and the code differ, either way (`crates/host/tests/public_names.rs`).

```text
sysml::translate(view: &dyn Reader, kept: &dyn Kept, named: &str) -> Result<Translated, NotTranslated>
```
