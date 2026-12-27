# Interface 1: storage

**Status: kept with its module since 2026-12-27.** `store` is a module other programs are built with too, so its code,
this interface and its detailed design are in the repository of shared modules.

**Built:** `store` holds code, since build 1 of 8.

**Kept with the module:** [docs/interfaces/01-storage.md](https://github.com/flo2-connector/modules/blob/main/docs/interfaces/01-storage.md)

flo2-core is built with the commit its `Cargo.toml` names, and the document that holds for flo2-core is the one at that
commit. flo2-core's tests read it there, beside the code. In flo2-core `graph` reads and commits through this interface,
`host` opens, copies and closes a store, and `tools` only passes an opened store on.
