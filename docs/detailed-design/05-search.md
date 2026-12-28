# Detailed design 5: `search`

**Status: agreed by the owner on 2026-12-05, and kept with its module since 2026-12-27.** `search` is a module other
programs are built with too, so its code, its interface and this document are in the repository of shared modules.

**Built:** `search` holds code, since build 3 of 8.

**Kept with the module:** [docs/detailed-design/05-search.md](https://github.com/flo2-connector/modules/blob/main/docs/detailed-design/05-search.md)

flo2-core is built with the commit its `Cargo.toml` names, and the document that holds for flo2-core is the one at
that commit. A change to `search` is made there and passes that repository's own check; flo2-core then names the
newer commit. The choices T1 to T7 keep their numbers there.

What was measured on flo2-core's designs, and when, with what each choice was weighed against, is in [the text
before the
move](https://github.com/flo2-connector/flo2-core/blob/9e2b5c1bbc82cdf490b8bd33628ee89a5b74f6418471814cdff3b893ce542c46/docs/detailed-design/05-search.md).
What flo2-core hands `search` is in [interface 15](../interfaces/15-text-search.md).
