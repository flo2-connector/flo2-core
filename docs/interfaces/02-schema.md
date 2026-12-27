# Interface 2: schema

**Status: proposed on 2026-12-02. Not agreed by the owner yet, except the points in section 7 that the owner
settled on 2026-12-02.** It is one of the interface documents that section 4 of the [module list](../modules.md)
calls for. It says what `schema` offers the modules that use it.

**Built:** `schema` holds code, since build 1 of 8.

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
  105 descriptions name a tool or a skill flo2-core does not keep, or promise what it does not work out, and are
  said otherwise as the files are read (2026-12-22; [interface 10](10-the-tools-as-a-client-sees-them.md),
  section 8). Where a description calls the program reflow2 it says flo2-core, in 20 places (2026-12-23; the same
  section). No type, property, value or rule differs.
- **One schema for a build of the program.** It is made once when the program starts and never changes while it
  runs. Every open design shares the one copy, and no lock guards it.
- It has a **version number**, read from the files. The program holds every version it knows as data, and a design says
  which one it is written under; a type is deprecated in a later version, never removed (the owner's decision of
  2026-12-17; [detailed design 2](../detailed-design/02-schema.md), section 3). There is one version today, 1.

## 3. What crosses

### Asks about the types

| Ask | Given | Answer |
|---|---|---|
| The schema's name and version | nothing | both |
| The versions the program knows (added 2026-12-22) | nothing | their numbers, oldest first; the last is the schema's own |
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
| Check a link | its type; at each end the record's type and its id (only the ids tell a link from a record to itself, and reflow2's refusal names the id; settled 2026-12-15); its properties | the same three things |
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
link type names a record type that does not exist, or a file holds a key that nothing reads, such as a misspelt one:
added 2026-12-27). The program does not start. This is a fault in the build, not in any design.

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
- A key in a schema file that nothing reads is refused, wherever it stands, and the file and the key are named (added
  2026-12-27).
- For every record and link of a real exported design, the check's answer equals reflow2 0.105.0's.

## 9. The names in the code

Every name `schema` makes public, beside what it belongs to in this document. A test reads this section and fails
when it and the module's public names differ, either way (`crates/host/tests/public_names.rs`; `schema` came under
it on 2026-12-15). A name that is not here is private to the module. Each name has one path. Changing what `schema`
offers means changing this table in the same pull request.

Only `graph`, `kinds`, `checks`, `exchange` and `tools` may use `schema` ([the module list](../modules.md)); the
others reach a value, a property map, the date arithmetic and the hash through `graph`, which hands them on
([interface 3](03-read-view-and-write-batch.md), section 9).

| What it belongs to | Names in `schema` |
|---|---|
| The one schema of the program, read from the built-in files (`tools` hands it to `graph` when it puts a design together); and the same, or why the files do not make one (only tests ask that way yet) | `schema::the_schema`, `schema::try_the_schema`, `schema::LoadError` |
| The schema, its name and its version, and the versions the program knows (section 3) | `schema::Schema`, `schema::Schema::name`, `schema::Schema::version`, `schema::Schema::versions_known` |
| The record types and the link types, by name | `schema::Schema::record_types`, `schema::Schema::link_types` |
| One record type and one link type: its definition | `schema::Schema::record_type`, `schema::RecordType`, `schema::Schema::link_type`, `schema::LinkType` |
| What a definition holds for a property: its kind of value, and the link it is paired with | `schema::PropertyDef`, `schema::ValueKind`, `schema::ValueKind::name`, `schema::TwinOf`, `schema::TwinEnd` |
| What a definition holds besides: the record types allowed at an end, where an end is open on purpose, what tells a type from one it is confused with, and the names other fields use for it | `schema::Ends`, `schema::Ends::WILDCARD`, `schema::Ends::accepts`, `schema::Ends::names`, `schema::DeliberateOpenness`, `schema::DeliberateOpenness::covers`, `schema::Discrimination`, `schema::ConfusedWith`, `schema::FieldTerm` |
| How a link type is read | `schema::LinkReading`, `schema::LinkReading::uses`, `schema::LinkReading::summary`, `schema::LinkReading::resolve`, `schema::Reading`, `schema::Reading::uses`, `schema::Reading::summary`, `schema::ReadingSplit` |
| The indexed and the full-text properties of a record type, and the full-text mark | `schema::Schema::indexed_properties`, `schema::Schema::fulltext_properties`, `schema::Schema::fulltext_mark` |
| The paired links | `schema::Schema::paired_links`, `schema::PairedLink` |
| The code of a type, and the type of a code | `schema::TypeCode`, `schema::TypeCode::LEN`, `schema::TypeCode::bytes`, `schema::Schema::type_code`, `schema::Schema::record_type_coded`, `schema::Schema::link_type_coded`, `schema::TypeKind` |
| The schema, described, for `describe_schema`: the whole vocabulary, one record type, one link type, what may link two types, and where a field's word lives | `schema::Schema::describe`, `schema::Vocabulary`, `schema::RecordTypeSpec`, `schema::LinkTypeSpec`, `schema::PropertySpec`, `schema::Schema::describe_record_type`, `schema::Schema::describe_record_type_required`, `schema::RecordTypeDetail`, `schema::Schema::describe_link_type`, `schema::Schema::link_types_between`, `schema::LinkQuery`, `schema::LinkTypeMatch`, `schema::LinkTypeMatch::is_exact`, `schema::EndMatch`, `schema::NotKnown`, `schema::Schema::field_terms`, `schema::Schema::types_called`, `schema::TermHome` |
| Each description flo2-core says otherwise, whole, with reflow2's own words for it (section 2): what a comparison with reflow2's replies reads them back with (only tests ask) | `schema::reflow2s_words` |
| Check a record, a link and one value, and what a check answers (section 3) | `schema::Schema::check_record`, `schema::Schema::check_link`, `schema::End`, `schema::Schema::check_value`, `schema::CheckReport`, `schema::CheckReport::is_accepted`, `schema::CheckReport::first_refusal`, `schema::Refusal`, `schema::RefusalKind` |
| What a refused write should have been, in reflow2's words, for the refusals `kinds` and `tools` word (kept from reflow2) | `schema::Schema::modelled_fits`, `schema::Schema::link_types_naming_records`, `schema::hints::REALIZES_TARGETS`, `schema::hints::realizes_target_hint`, `schema::hints::named_replacement`, `schema::hints::declared_refs`, `schema::hints::widen_whole_numbers` |
| The value of a property, and a property map, whose copies share one map until one of them is changed (`props!` writes one out) | `schema::Value`, `schema::Value::as_str`, `schema::Value::as_i64`, `schema::Value::as_f64`, `schema::Value::as_bool`, `schema::Value::is_null`, `schema::Value::type_name`, `schema::Properties`, `schema::Properties::new`, `schema::props!` |
| Calendar arithmetic on the dates a property holds (reflow2's `dates.rs`, kept as it is) | `schema::dates::parse_day`, `schema::dates::days_between`, `schema::dates::civil_from_days`, `schema::dates::today_utc`, `schema::dates::claim_age`, `schema::dates::ClaimAge`, `schema::dates::ClaimAge::is_silent` |
| The hash an id is made with | `schema::fnv1a` |
| The record type names, as constants, and all of them in the order of the schema files ([detailed design 2](../detailed-design/02-schema.md), choice S5) | `schema::names::record::ACTOR`, `schema::names::record::ALL`, `schema::names::record::ARTIFACT`, `schema::names::record::CAPABILITY`, `schema::names::record::CHANGE_EVENT`, `schema::names::record::COMPONENT`, `schema::names::record::CONSTRAINT`, `schema::names::record::CONTRIBUTOR`, `schema::names::record::DECISION`, `schema::names::record::DESIGN_EPOCH`, `schema::names::record::DESIGN_RULE`, `schema::names::record::DIMENSION_ASSESSMENT`, `schema::names::record::DIMENSION_OBSERVATION`, `schema::names::record::DRIFT_EVENT`, `schema::names::record::ENVIRONMENT`, `schema::names::record::ENVIRONMENT_RULE`, `schema::names::record::FLOW`, `schema::names::record::FRAGMENT`, `schema::names::record::INFERENCE`, `schema::names::record::INTERFACE`, `schema::names::record::PROJECT`, `schema::names::record::QUESTION`, `schema::names::record::READINESS_ASSESSMENT`, `schema::names::record::RELEASE`, `schema::names::record::REQUIREMENT`, `schema::names::record::RESOURCE`, `schema::names::record::SNAPSHOT`, `schema::names::record::TEMPORAL_FACT`, `schema::names::record::VERIFICATION` |
| The link type names, the same way | `schema::names::link::ABOUT_ENTITY`, `schema::names::link::ACTS_FOR`, `schema::names::link::ALL`, `schema::names::link::ALLOCATED_TO`, `schema::names::link::ANNOTATES`, `schema::names::link::ANSWERS`, `schema::names::link::ANTICIPATES`, `schema::names::link::ASKS_ABOUT`, `schema::names::link::ASSESSED_ON`, `schema::names::link::AT_EPOCH`, `schema::names::link::AUTHORED_BY`, `schema::names::link::BLOCKS`, `schema::names::link::CALIBRATED_AGAINST`, `schema::names::link::CAUSES`, `schema::names::link::CHANGED`, `schema::names::link::CLAIMS`, `schema::names::link::CLOSES`, `schema::names::link::COMPLEMENTS`, `schema::names::link::COMPLIES_WITH`, `schema::names::link::CONCLUDES`, `schema::names::link::CONSTRAINS`, `schema::names::link::CONSUMES`, `schema::names::link::CONTAINS`, `schema::names::link::CONTAINS_EPOCH`, `schema::names::link::CONTRADICTS`, `schema::names::link::DECOMPOSES`, `schema::names::link::DEPENDS_ON`, `schema::names::link::DEPLOYED_TO`, `schema::names::link::DOCUMENTS`, `schema::names::link::DUPLICATES`, `schema::names::link::EQUIVALENT_TO`, `schema::names::link::EVOLVES_INTO`, `schema::names::link::GATED_ON`, `schema::names::link::GOVERNED_BY`, `schema::names::link::HAS_OBSERVATION`, `schema::names::link::HAS_READINESS`, `schema::names::link::HAS_SNAPSHOT`, `schema::names::link::HAS_TEMPORAL_FACT`, `schema::names::link::IMPLEMENTS`, `schema::names::link::IMPOSES`, `schema::names::link::INCLUDES`, `schema::names::link::INTERACTS_WITH`, `schema::names::link::INVALIDATES`, `schema::names::link::MASKS`, `schema::names::link::MITIGATES`, `schema::names::link::OBSERVED_IN`, `schema::names::link::OBSOLETES`, `schema::names::link::OCCURS_DURING`, `schema::names::link::OPERATES_IN`, `schema::names::link::OWNED_BY`, `schema::names::link::PART_OF_FLOW`, `schema::names::link::PERFORMED_IN`, `schema::names::link::PRECEDES`, `schema::names::link::PREMISE_OF`, `schema::names::link::PRODUCES`, `schema::names::link::PROVIDES`, `schema::names::link::PUTS_TOGETHER`, `schema::names::link::REALIZES`, `schema::names::link::REQUIRES_RESOURCE`, `schema::names::link::RISKS`, `schema::names::link::SATISFIES`, `schema::names::link::SCHEDULED_FOR`, `schema::names::link::SPECIFIES`, `schema::names::link::SUPERSEDES`, `schema::names::link::SUPPLEMENTS`, `schema::names::link::TRIGGERS`, `schema::names::link::VALID_FROM`, `schema::names::link::VALID_TO`, `schema::names::link::VERIFIES`, `schema::names::link::VIOLATES`, `schema::names::link::VIOLATES_RULE`, `schema::names::link::YIELDED` |

## 10. How each function is called

Every public function the section above lists, and every function of a trait it lists, written as it is called: what
it is given, in order, and what it answers. A test reads this section and fails when it and the code differ, either
way (`crates/host/tests/public_names.rs`; added 2026-12-16). Changing how a function is called means changing its
line here in the same pull request.

```text
schema::CheckReport::first_refusal(&self) -> Option<&Refusal>
schema::CheckReport::is_accepted(&self) -> bool
schema::DeliberateOpenness::covers(&self, from_type: &str, to_type: &str) -> bool
schema::Ends::accepts(&self, record_type: &str) -> bool
schema::Ends::names(&self) -> &[String]
schema::LinkReading::resolve(&self, value_of: impl Fn(&str) -> Vec<String>) -> Vec<Reading>
schema::LinkReading::summary(&self) -> String
schema::LinkReading::uses(&self, primitive: &str) -> bool
schema::LinkTypeMatch::is_exact(&self) -> bool
schema::Reading::summary(&self) -> String
schema::Reading::uses(&self, primitive: &str) -> bool
schema::Properties::new() -> Self
schema::Schema::check_link(&self, link_type: &str, from: End<'_>, to: End<'_>, properties: Properties) -> CheckReport
schema::Schema::check_record(&self, record_type: &str, properties: Properties) -> CheckReport
schema::Schema::check_value(&self, type_name: &str, property: &str, value: &Value) -> Option<Refusal>
schema::Schema::describe(&self) -> Vocabulary
schema::Schema::describe_link_type(&self, name: &str) -> Result<LinkTypeSpec, NotKnown>
schema::Schema::describe_record_type(&self, name: &str) -> Result<RecordTypeDetail, NotKnown>
schema::Schema::describe_record_type_required(&self, name: &str) -> Result<RecordTypeSpec, NotKnown>
schema::Schema::field_terms(&self) -> Vec<TermHome>
schema::Schema::fulltext_mark(&self) -> &str
schema::Schema::fulltext_properties(&self, record_type: &str) -> Option<&[String]>
schema::Schema::indexed_properties(&self, record_type: &str) -> Option<&[String]>
schema::Schema::link_type(&self, name: &str) -> Option<&LinkType>
schema::Schema::link_type_coded(&self, code: [u8; TypeCode::LEN]) -> Option<&str>
schema::Schema::link_types(&self) -> impl ExactSizeIterator<Item = &str> + '_
schema::Schema::link_types_between(&self, from_type: &str, to_type: &str) -> Result<LinkQuery, NotKnown>
schema::Schema::link_types_naming_records(&self) -> Vec<&str>
schema::Schema::modelled_fits(&self, link_type: &str, from_type: &str, to_type: &str) -> Vec<String>
schema::Schema::name(&self) -> &str
schema::Schema::paired_links(&self) -> &[PairedLink]
schema::Schema::record_type(&self, name: &str) -> Option<&RecordType>
schema::Schema::record_type_coded(&self, code: [u8; TypeCode::LEN]) -> Option<&str>
schema::Schema::record_types(&self) -> impl ExactSizeIterator<Item = &str> + '_
schema::Schema::type_code(&self, name: &str) -> Option<TypeCode>
schema::Schema::types_called(&self, word: &str) -> Vec<TermHome>
schema::Schema::version(&self) -> u32
schema::Schema::versions_known(&self) -> &[u32]
schema::TypeCode::bytes(self) -> [u8; 8]
schema::Value::as_bool(&self) -> Option<bool>
schema::Value::as_f64(&self) -> Option<f64>
schema::Value::as_i64(&self) -> Option<i64>
schema::Value::as_str(&self) -> Option<&str>
schema::Value::is_null(&self) -> bool
schema::Value::type_name(&self) -> &'static str
schema::ValueKind::name(self) -> &'static str
schema::dates::ClaimAge::is_silent(&self) -> bool
schema::dates::civil_from_days(z: i64) -> String
schema::dates::claim_age(props: &Properties, today: &str) -> ClaimAge
schema::dates::days_between(from: &str, to: &str) -> Option<i64>
schema::dates::parse_day(s: &str) -> Option<i64>
schema::dates::today_utc() -> String
schema::fnv1a(input: &str) -> u64
schema::hints::declared_refs(defs: &BTreeMap<String, PropertyDef>, props: &Properties) -> Vec<(String, String)>
schema::hints::named_replacement(schema: &Schema, link_type: &str, _from_type: &str, to_type: &str) -> Option<String>
schema::hints::realizes_target_hint(target_type: &str) -> Option<String>
schema::hints::widen_whole_numbers(defs: &BTreeMap<String, PropertyDef>, props: &mut Properties)
schema::reflow2s_words() -> Result<BTreeMap<String, String>, LoadError>
schema::the_schema() -> &'static Schema
schema::try_the_schema() -> Result<&'static Schema, &'static LoadError>
```
