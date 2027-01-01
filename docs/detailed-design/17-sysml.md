# Detailed design 17: `sysml`

**Status: the module and what it may use were agreed by the owner on 2027-01-01.** It is the seventeenth detailed design ([the
order](README.md)). It says how `sysml` keeps [interface 20 (a design in SysML)](../interfaces/20-a-design-in-sysml.md), on
top of `graph`, `schema`, `views` and `kinds`.

**Built:** `sysml` holds code, since build 8 of 8.

## 1. What `sysml` is for

Turning a design into SysML version 2 text, with a report of everything that was left out or went only in part. It only
translates: it writes nothing into the design and opens no file. `tools` alone uses it, for `export_graph` with `format`
`sysml` ([interface 10](../interfaces/10-the-tools-as-a-client-sees-them.md), section 11).

## 2. Its parts

One crate, `sysml`.

| Part | Holds |
|---|---|
| `gather.rs` | which records go, what each becomes with its words, which stay behind and why, and what is inside what |
| `links.rs` | what each link becomes, with the ports, the steps, what a check is of, and the values and calculations that go with a number |
| `text.rs` | the text, from what the two gathered |
| `names.rs` | how a name, an id and a piece of text are written, and a name no other element beside it has |
| `units.rs` | the units a number may go across in, each with the standard's own |
| `report.rs` | the report, counted as the rest goes |

```mermaid
flowchart TB
  tools["tools: export_graph"]
  subgraph s["sysml"]
    gather["gather: the records"]
    links["links: the links"]
    text["text: the text"]
    report["report: what was left out"]
  end
  view["graph: a read view"]
  kept["views: what is withdrawn"]
  calc["kinds: a kept calculation's formula"]
  tools --> gather --> links --> text
  gather --> report
  links --> report
  gather --> view
  gather --> kept
  links --> view
  links --> calc
```

## 3. How the ask is carried out

1. **The people are read first**, for their names: words that hold one are pointed out in the report.
2. **Each record of a type that goes is made an element**, or counted as left out with the reason: withdrawn, dropped, over,
   a statement of an argument. A type that stays behind is counted without reading it, but for its first five ids.
3. **Parts are put inside parts and needs inside needs.** One held twice is inside the first by id. A ring, which no design
   should hold, is opened at the first by id. The links not said by nesting are dependencies.
4. **Each link is read once, by its type**, and becomes a line of an element, a line in the package of links, or a row of the
   report. Several that make one thing together (a join's two sides, a flow's steps, what a check is of) are gathered and
   written when every link is read. What parts offer is read before what they use: a part that does both has one port, of
   what it offers, and so keeps its joins to the parts that use it.
5. **A reason, an open question or a risk about nothing that went is taken off again** and counted.
6. **The text is written from the elements in order of id.** Nesting is walked with a list of what is still to be written, so
   its depth is bound by memory and not by the program's stack.

**References.** An element is referred to by its id, which one record has; a name may be another's too. What satisfies,
checks, allocates or joins names a feature of a feature with a dot; a dependency and a note name an element with `::`. The
reference software refuses each in the other's place. A port's type is the one thing named by its name, since the conjugate
of a short name is refused.

**Names.** Two elements beside each other with one name are valid, with a warning. The second here gets its id behind its
name, and the report says so. So does one called as this module's own packages, or as what every part has already.

**Units.** A number crosses as a number only in a unit the standard's library holds, or one that is a whole multiple or
fraction of one it holds. Every other goes as words, which every limit has in any case.

## 4. Choices

| # | The choice | The ways | Chosen, and why |
|---|---|---|---|
| Y1 | Where the text is asked for | a tool of its own; an argument of `export_graph` | an argument: it is an export, and every tool served costs each session room |
| Y2 | What a need met in part is | `satisfy` with a remark; a dependency | a dependency (the owner's word): `satisfy` read by another program says the need is met |
| Y3 | Notes of flo2-core's own kind, for what SysML lacks | a library of them sent along; nothing | nothing (the owner's word): the receiver's program knows none of them |
| Y4 | Library names | brought in at the top; written whole each time | whole: nothing of a design's can hide one, and a part cut out of the text still reads |
| Y5 | A file there that holds a design's own export | replaced when the call says `overwrite`; refused | refused: the one can be read back and the other cannot |

## 5. Tests

`crates/sysml/tests/a_design_in_sysml.rs` runs the module on the stand-in design of `graph` and the stand-in results of
`views`. It holds the text of a small design, and makes one with every type of record, every value of every fixed list and
every type of link between every two types it may join, and counts that nothing is lost unseen.

**That the text is SysML is not shown by these.** The standard's own reference software says it: release 2026-10 of the SysML
version 2 pilot implementation, a Java program of some 100 MB, which is not fetched at every check. Whoever changes what this
module writes has the texts written out, one of them a value in every unit, and read by it, with a broken one beside them:

```text
SAID=<a folder> cargo test -p sysml -- --ignored written_out
```

`crates/host/tests/without_sysml.rs` tries a flo2-core built without the module.

## 6. Failures

As interface 20, section 5. Nothing is answered in part.

## 7. Threads, memory and disk

None of its own. It holds the records that go, and the text, while the call runs: a few times the size of the design's own
export at most.

## 8. What comes from reflow2 0.105.0

Nothing.

## 9. Changes this asks of interface documents

`kinds::calculation::formula_kept` (interface 13); `tools::below::Translates` (interface 7); the argument `format` of
`export_graph` (interface 10, sections 8 and 11).

## 10. Left for the owner

Nothing.
