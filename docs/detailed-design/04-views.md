# Detailed design 4: `views`

**Status: agreed by the owner on 2026-12-05, and kept with its module since 2026-12-27.** `views` is a module other
programs are built with too, so its code, its interface and this document are in the repository of shared modules.

**Built:** `views` holds code, since build 1 of 8.

**Kept with the module:** [docs/detailed-design/04-views.md](https://github.com/flo2-connector/modules/blob/main/docs/detailed-design/04-views.md)

flo2-core is built with the commit its `Cargo.toml` names, and the document that holds for flo2-core is the one at
that commit. A change to `views` is made there and passes that repository's own check; flo2-core then names the
newer commit. The choices V1 to V6 keep their numbers there, and so do the parts flo2-core's other documents point
at: "The ids chained to a record", "When the network is kept", and section 6 for the centrality measure's threads
and memory.

What was measured on flo2-core's designs, and when, with what each choice was weighed against, is in [the text
before the
move](https://github.com/flo2-connector/flo2-core/blob/9e2b5c1bbc82cdf490b8bd33628ee89a5b74f6418471814cdff3b893ce542c46/docs/detailed-design/04-views.md)
and in [checks.md](../checks.md), section 5. What flo2-core hands `views` is in [interface
14](../interfaces/14-derived-results.md).
