# Detailed design 1: `store`

**Status: agreed by the owner on 2026-12-04, and kept with its module since 2026-12-27.** `store` is a module other
programs are built with too, so its code, its interface and this document are in the repository of shared modules.

**Built:** `store` holds code, since build 1 of 8.

**Kept with the module:** [docs/detailed-design/01-store.md](https://github.com/flo2-connector/modules/blob/main/docs/detailed-design/01-store.md)

flo2-core is built with the commit its `Cargo.toml` names, and the document that holds for flo2-core is the one at that
commit. A change to `store` is made there and passes that repository's own check; flo2-core then names the newer commit.
