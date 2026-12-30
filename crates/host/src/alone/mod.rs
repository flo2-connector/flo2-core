//! `host` alone: every way the program runs, over a stand-in for the modules below it (`stand_in.rs`). Nothing real of
//! `callpath`, `hub` or `store` runs here (`crates/host/tests/tested_alone.rs` holds these files to it); the tests
//! beside each file of the module, and the ones in `tests/`, run the same ways on the real ones.

mod beside_an_agent;
mod copies;
mod door;
mod exports;
mod finder;
mod many_designs;
mod own_machine;
mod sessions;
mod shell;
pub mod stand_in;

use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use crate::folder::store_under;
use crate::local::{Making, OwnDesign};
use stand_in::StandIn;

/// A folder of the test's own, taken away with it.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("flo2-core-alone-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn at(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    /// The store of the design in the folder `name` here.
    fn store(&self, name: &str) -> PathBuf {
        store_under(&self.at(name))
    }

    /// A design in the folder `name` here, made as the program makes one and closed again: its id.
    fn design(&self, below: &StandIn, name: &str) -> String {
        let store = self.store(name);
        OwnDesign::at_start(below.clone(), store.clone(), Making::AtStart, false)
            .unwrap()
            .close()
            .unwrap();
        named(&store)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The id the identity file beside the store at `store` names.
fn named(store: &Path) -> String {
    crate::making::read(store).unwrap().unwrap().graph_id
}

/// The arguments of a call.
fn args(value: Value) -> Option<Map<String, Value>> {
    value.as_object().cloned()
}
