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

use graph::{Beside, ChangeList, GraphError, Identity, StopSignal, WriterFacts};
use kinds::common::pin::Pin;
use search::IndexPlace;

use crate::below::Below;
use crate::served::Opened;

/// An open design. `host` holds it without looking inside it.
#[derive(Debug)]
pub struct Assembled<B: Below = crate::AsItRuns> {
    design: B::Design,
    views: B::Views,
    search: B::Search,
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
pub fn put_together<B: Below>(
    place: &store::Place,
    store: B::Store,
    new: Option<(String, String)>,
) -> Result<Assembled<B>, String> {
    let index = if B::is_read_only(&store) {
        IndexPlace::Memory
    } else {
        IndexPlace::beside(place)
    };
    assemble(store, &index, new)
}

fn assemble<B: Below>(
    store: B::Store,
    index: &IndexPlace,
    new: Option<(String, String)>,
) -> Result<Assembled<B>, String> {
    let identity = new.map(|(id, name)| Identity::new(id, name));
    let design = B::on_store(store, identity).map_err(|e| e.to_string())?;
    B::register_rules(&design).map_err(|e| e.to_string())?;
    let views = B::register_views(&design).map_err(|e| e.to_string())?;
    let search = B::attach_search(&design, index, views.clone()).map_err(|e| e.to_string())?;
    B::seal(&design);
    Ok(Assembled {
        design,
        views,
        search,
    })
}

impl<B: Below> Assembled<B> {
    /// The open design.
    pub fn design(&self) -> &B::Design {
        &self.design
    }

    /// The results kept current from each commit.
    pub fn views(&self) -> &B::Views {
        &self.views
    }

    /// The text index, following behind.
    pub fn search(&self) -> &B::Search {
        &self.search
    }

    /// The design's id.
    pub fn id(&self) -> String {
        B::identity(&self.design).id
    }

    /// The design's name.
    pub fn name(&self) -> String {
        B::identity(&self.design).name
    }

    /// The pins it keeps of other designs, as it stands: what a call on a person's own machine may be aimed at (interface
    /// 8, section 3). Read here for `callpath` and `host`, which hand them to `hub`.
    pub fn pins(&self) -> Result<Vec<Pin>, GraphError> {
        B::pins(&B::view(&self.design))
    }

    /// Take the design apart: once the text index has confirmed the last commit, the store, ready to
    /// close (interface 7, section 3).
    pub fn take_apart(self) -> Result<B::Store, String> {
        let Assembled {
            design,
            views,
            search,
        } = self;
        B::wait_confirmed(&search).map_err(|e| e.to_string())?;
        B::let_go(&search);
        drop((views, search));
        B::into_store(design).ok_or_else(|| "the design is still in use".to_string())
    }
}

/// The design the program runs on, as `callpath` holds it.
impl<B: Below> Opened for Assembled<B> {
    type Design = B::Design;
    type View = B::View;
    type Batch = B::Batch;
    type Views = B::Views;
    type Search = B::Search;

    fn identity(&self) -> Identity {
        B::identity(&self.design)
    }

    fn made_under(&self) -> Option<u32> {
        B::made_under(&self.design)
    }

    fn whole(&self) -> &B::Design {
        &self.design
    }

    fn kept(&self) -> &B::Views {
        &self.views
    }

    fn index(&self) -> &B::Search {
        &self.search
    }

    fn seen(&self, stop: StopSignal, beside: Option<Beside>) -> B::View {
        let view = B::with_stop(&B::view(&self.design), stop);
        match beside {
            Some(beside) => B::with_beside(&view, beside),
            None => view,
        }
    }

    fn write(
        &self,
        wait: Duration,
        facts: WriterFacts,
        stop: StopSignal,
        beside: Option<Beside>,
    ) -> Result<B::Batch, GraphError> {
        let mut batch = B::batch(&self.design, wait, facts)?;
        B::set_stop(&mut batch, stop);
        if let Some(beside) = beside {
            B::set_beside(&mut batch, beside);
        }
        Ok(batch)
    }

    fn commit(batch: B::Batch) -> Result<ChangeList, GraphError> {
        B::commit(batch)
    }

    fn discard(batch: B::Batch) {
        B::discard(batch);
    }

    fn reads(&self) -> u64 {
        let stats = B::store_stats(&self.design);
        stats.values_copied_out + stats.keys_passed_over
    }
}

#[cfg(test)]
mod tests {
    use crate::{key_spaces, put_together};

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
