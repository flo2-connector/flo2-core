//! Putting a design together, and taking it apart (interface 7, "the one function beside the
//! handlers"; detailed design 11, file `assemble.rs`).
//!
//! `host` opens the store with the key spaces `graph` names, and hands it here; for a store it has
//! just made, also the new design's id and name, which `graph` writes in the store's first commit
//! (detailed design 13, choice R2). `views` is registered with the definitions `kinds` hands it
//! (choice V1). The text index is attached as the consumer that follows behind, with its definitions
//! and the place of the index (detailed design 11, step 4), and taking the design apart waits until it
//! has confirmed the last commit. The kinds' rules are registered first, once (detailed design 6,
//! "Registering, once"); the units that register any so far are listed in `kinds::register_rules`.

use std::time::Duration;

use graph::{Beside, ChangeList, GraphError, StopSignal, WriterFacts};
use hub::far::AnswersForOthers;

use crate::served::Opened;

/// An open design. `host` holds it without looking inside it.
#[derive(Debug)]
pub struct Assembled {
    design: graph::Design,
    views: views::Views,
    search: search::Search,
}

/// The key spaces `graph` names, for `host` to open a store with (interface 1: "named by `graph`").
pub fn key_spaces() -> Vec<store::KeySpace> {
    graph::key_spaces()
}

/// Before `host` opens the store at `place` for writing: whether the design there is written under a schema version
/// this program knows, asked without writing anything, or the refusal in `graph`'s words. Any other fault is left for
/// the open itself to say.
pub fn look_first(place: &store::Place) -> Result<(), String> {
    graph::Design::look_first(schema::the_schema(), place).map_err(|e| e.to_string())
}

/// Put a design together from the store `host` opened at `place` (interface 7, section 3): its text index kept in a
/// directory of its own beside the store (choice T2), so an open takes in only the lists the index has not confirmed
/// and rebuilds nothing. `host` hands over the place with the store, on the owner's word of 2026-12-07: a store does
/// not say where it is, and with the index kept in memory every open read every record to build it again (2,002
/// stored items at 1,000 records, 20,002 at 10,000; one beside the store).
///
/// The index stays in memory for the in-memory store, and for a store opened read-only: such an open may be a second
/// program reading a design another one holds (flo2.io times `loop_status` that way), and it may not write an index
/// beside a store it may not change, nor take the lock of the index the holder writes.
pub fn put_together(
    place: &store::Place,
    store: store::Store,
    new: Option<(String, String)>,
) -> Result<Assembled, String> {
    let index = if store.is_read_only() {
        search::IndexPlace::Memory
    } else {
        search::IndexPlace::beside(place)
    };
    assemble(store, &index, new)
}

fn assemble(
    store: store::Store,
    index: &search::IndexPlace,
    new: Option<(String, String)>,
) -> Result<Assembled, String> {
    let identity = new.map(|(id, name)| graph::Identity::new(id, name));
    let design = graph::Design::from_store(schema::the_schema(), store, identity)
        .map_err(|e| e.to_string())?;
    kinds::register_rules(&design).map_err(|e| e.to_string())?;
    let views = views::Views::register(&design, kinds::common::definitions::view_definitions())
        .map_err(|e| e.to_string())?;
    let search = search::Search::attach(
        &design,
        kinds::common::definitions::search_definitions(),
        index,
        views.clone(),
    )
    .map_err(|e| e.to_string())?;
    design.seal();
    Ok(Assembled {
        design,
        views,
        search,
    })
}

impl Assembled {
    /// The open design.
    pub fn design(&self) -> &graph::Design {
        &self.design
    }

    /// The results kept current from each commit.
    pub fn views(&self) -> &views::Views {
        &self.views
    }

    /// The text index, following behind.
    pub fn search(&self) -> &search::Search {
        &self.search
    }

    /// The design's id.
    pub fn id(&self) -> String {
        self.design.identity().id
    }

    /// The design's name.
    pub fn name(&self) -> String {
        self.design.identity().name
    }

    /// The pins it keeps of other designs, as it stands: what a call on a person's own machine may be aimed at (interface
    /// 8, section 3). Read here for `callpath` and `host`, which hand them to `hub`.
    pub fn pins(&self) -> Result<Vec<kinds::common::pin::Pin>, graph::GraphError> {
        kinds::common::pin::pins(&self.design.view())
    }

    /// Take the design apart: once the text index has confirmed the last commit, the store, ready to
    /// close (interface 7, section 3).
    pub fn take_apart(self) -> Result<store::Store, String> {
        let Assembled {
            design,
            views,
            search,
        } = self;
        search.wait_confirmed().map_err(|e| e.to_string())?;
        search.let_go();
        drop((views, search));
        design
            .into_store()
            .map_err(|_| "the design is still in use".to_string())
    }
}

/// The design the program runs on, as `callpath` holds it.
impl Opened for Assembled {
    type Design = graph::Design;
    type View = graph::View;
    type Batch = graph::Batch;
    type Views = views::Views;
    type Search = search::Search;

    fn identity(&self) -> graph::Identity {
        self.design.identity()
    }

    fn whole(&self) -> &graph::Design {
        &self.design
    }

    fn kept(&self) -> &views::Views {
        &self.views
    }

    fn index(&self) -> &search::Search {
        &self.search
    }

    fn seen(&self, stop: StopSignal, beside: Option<Beside>) -> graph::View {
        self.view(stop, beside)
    }

    fn write(
        &self,
        wait: Duration,
        facts: WriterFacts,
        stop: StopSignal,
        beside: Option<Beside>,
    ) -> Result<graph::Batch, GraphError> {
        let mut batch = self.design.batch(wait, facts)?;
        batch.set_stop(stop);
        if let Some(beside) = beside {
            batch.set_beside(beside);
        }
        Ok(batch)
    }

    fn commit(batch: graph::Batch) -> Result<ChangeList, GraphError> {
        batch.commit().map(|receipt| receipt.changes)
    }

    fn discard(batch: graph::Batch) {
        batch.discard();
    }

    fn reads(&self) -> u64 {
        let stats = self.design.store_stats();
        stats.values_copied_out + stats.keys_passed_over
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_design_put_together_finds_what_was_written_and_comes_apart_with_its_index_confirmed() {
        let store = store::Store::open(
            &store::Place::Memory,
            &key_spaces(),
            store::OpenMode::MakeNew,
        )
        .unwrap();
        let assembled = put_together(
            &store::Place::Memory,
            store,
            Some(("0123456789abcdef".into(), "test".into())),
        )
        .unwrap();
        let design = assembled.design();
        let mut b = design
            .batch(
                std::time::Duration::from_secs(5),
                graph::WriterFacts::nobody("a test"),
            )
            .unwrap();
        b.put_record(
            "Requirement",
            "req:pump",
            graph::props! {"name" => "Pump start", "statement" => "The pump starts within two seconds."},
            graph::Expect::New,
        )
        .unwrap();
        b.commit().unwrap();
        let found = assembled
            .search()
            .search(&design.view(), "pump", None, 10, None)
            .unwrap();
        assert_eq!(found.hits.len(), 1);
        let last = graph::Reader::commit_number(&design.view());
        let store = assembled.take_apart().unwrap();
        assert_eq!(graph::CommitNumber::from(store.last_commit_number()), last);
    }

    #[test]
    fn a_store_in_a_folder_has_its_index_beside_it() {
        assert_eq!(
            search::IndexPlace::beside(&store::Place::Folder("/projects/a/.flo2/graph".into())),
            search::IndexPlace::Folder("/projects/a/.flo2/graph.search".into())
        );
        assert_eq!(
            search::IndexPlace::beside(&store::Place::Folder("/projects/a/.flo2/graph/".into())),
            search::IndexPlace::Folder("/projects/a/.flo2/graph.search".into())
        );
        assert_eq!(
            search::IndexPlace::beside(&store::Place::Memory),
            search::IndexPlace::Memory
        );
    }
}
