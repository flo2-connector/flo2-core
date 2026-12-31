# Detailed design 16: `calc`

**Status: kept with its module.** `calc` is a module other programs are built with too, so its code, its interface and
this document are in the repository of shared modules. The owner added it on 2026-12-31.

**Built:** `calc` holds code, since build 8 of 8.

**Kept with the module:** [docs/detailed-design/16-calc.md](https://github.com/flo2-connector/modules/blob/main/docs/detailed-design/16-calc.md)

flo2-core is built with the commit its `Cargo.toml` names, and the document that holds for flo2-core is the one at that
commit. A change to `calc` is made there and passes that repository's own check; flo2-core then names the newer commit.
What flo2-core hands `calc` is in [interface 19](../interfaces/19-a-calculation.md), and what it does with the answer in
[detailed design 6](06-kinds.md), section 3, "A number worked out, and kept in step".
