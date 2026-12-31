# Interface 19: a calculation

**Status: kept with its module.** `calc` is a module other programs are built with too, so its code, this interface and
its detailed design are in the repository of shared modules. The owner added it on 2026-12-31.

**Built:** `calc` holds code, since build 8 of 8.

**Kept with the module:** [docs/interfaces/19-a-calculation.md](https://github.com/flo2-connector/modules/blob/main/docs/interfaces/19-a-calculation.md)

flo2-core is built with the commit its `Cargo.toml` names, and the document that holds for flo2-core is the one at that
commit.

## Who asks, in flo2-core

| Module | What it does at this boundary |
|---|---|
| `kinds` | its calculation unit hands `calc` a formula with its inputs, keeps the text it gives, and works a kept one out again when a quantity it used changes ([interface 13](13-what-a-kind-offers.md)) |

## What flo2-core hands in

- **An input the design holds** has the source `{"design_quantity": id}` for a quantity (a Constraint with a `limit`), and
  `{"design_node": id}` for a kept calculation. These are flo2-calc's own names, so a text flo2-core kept reads there too.
- **Its value** is what that quantity's own calculation gave exactly, when it has one, and otherwise the number the record
  holds. A third stays a third through a chain of numbers.
- **The bounds** are `calc`'s own.

## What flo2-core keeps

The text whole, in the `signature` of an Artifact, and the text's own `content_hash` as that Artifact's `checksum`. A
program that reads such a record goes by its reply's `run_again`, which no other record holds
([interface 10](10-the-tools-as-a-client-sees-them.md), section 11, "What a kept calculation says when it is read").
