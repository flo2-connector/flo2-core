//! The last run of each thing that marks its runs, and how many records of each type the design's commits have made
//! (2026-12-18; increment "a change leaves something owed", step 6; interface 3, section 3 and rule 14).
//!
//! Both are kept in `meta`, so neither costs a read of a record. A write batch is told that something ran
//! ([`crate::Batch::mark_ran`]); its commit writes the commit's number beside the name, with the count of records
//! made as it stands after that commit. A read view answers both from the `meta` of its own commit
//! ([`crate::View::runs`]), so what was made since a run is the count now less the count kept with the run. `graph`
//! names no type and no run: the caller names both.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::CommitNumber;

/// One run as `meta` keeps it: the commit it ran at, and how many records of each type the design's commits had
/// made after that commit.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub(crate) struct RunMark {
    pub(crate) commit: u64,
    #[serde(default)]
    pub(crate) made: BTreeMap<String, u64>,
}

/// The last run of each thing that marks its runs, and the count of records made, as a read view's commit holds
/// them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Runs {
    pub(crate) made: BTreeMap<String, u64>,
    pub(crate) last: BTreeMap<String, RunMark>,
}

impl Runs {
    /// The commit at which the run of this name last ran, or none when it never ran on this design (or not since
    /// an import cleared the marks).
    pub fn ran_at(&self, name: &str) -> Option<CommitNumber> {
        self.last.get(name).map(|run| CommitNumber::new(run.commit))
    }

    /// How many records of `record_type` the design's commits have made since the run of this name last ran: the
    /// records made by the commits after the one it ran at. None when it never ran. A record made and deleted in
    /// one batch is not made, as the commit's list of changes does not hold it.
    pub fn made_since(&self, name: &str, record_type: &str) -> Option<u64> {
        let run = self.last.get(name)?;
        let now = self.made.get(record_type).copied().unwrap_or(0);
        let then = run.made.get(record_type).copied().unwrap_or(0);
        Some(now.saturating_sub(then))
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use crate::{Design, Expect, WriterFacts, props};

    /// A design on `store`'s stand-in: `graph` is tested here with nothing real below it.
    fn design() -> Design {
        let store = store::stand_in::StandInStore::new(&crate::key_spaces()).unwrap();
        let new = Some(crate::Identity::new("00000000000000aa", "runs"));
        Design::from_store(schema::the_schema(), store, new).unwrap()
    }

    fn batch(design: &Design) -> crate::Batch {
        design
            .batch(Duration::from_secs(1), WriterFacts::nobody("a test"))
            .unwrap()
    }

    fn requirement(b: &mut crate::Batch, id: &str) {
        b.put_record(
            "Requirement",
            id,
            props! {"name" => "A", "statement" => "A holds."},
            Expect::New,
        )
        .unwrap();
    }

    #[test]
    fn a_batch_told_a_run_ran_commits_its_mark_with_an_empty_list_when_it_writes_nothing_else() {
        let design = design();
        assert_eq!(design.view().runs().unwrap(), super::Runs::default());
        let mut b = batch(&design);
        b.mark_ran("the files compared");
        let receipt = b.commit().unwrap();
        assert!(receipt.committed);
        assert!(receipt.changes.entries.is_empty());
        let runs = design.view().runs().unwrap();
        assert_eq!(runs.ran_at("the files compared"), Some(receipt.commit));
        assert_eq!(runs.ran_at("the checks fed back"), None);
        assert_eq!(runs.made_since("the checks fed back", "Requirement"), None);
        // A batch that is let go of marks nothing.
        let mut b = batch(&design);
        b.mark_ran("the checks fed back");
        b.discard();
        assert_eq!(
            design.view().runs().unwrap().ran_at("the checks fed back"),
            None
        );
    }

    #[test]
    fn what_was_made_since_a_run_is_counted_from_each_commits_list_and_a_view_reads_its_own_commit()
    {
        let design = design();
        let mut b = batch(&design);
        requirement(&mut b, "req:a");
        b.mark_ran("the files compared");
        b.commit().unwrap();
        let at_the_run = design.view();
        let mut b = batch(&design);
        requirement(&mut b, "req:b");
        requirement(&mut b, "req:c");
        b.commit().unwrap();
        // A record made and deleted in one batch is not made.
        let mut b = batch(&design);
        requirement(&mut b, "req:d");
        b.delete_record("Requirement", "req:d").unwrap();
        b.commit().unwrap();
        let runs = design.view().runs().unwrap();
        assert_eq!(
            runs.made_since("the files compared", "Requirement"),
            Some(2)
        );
        assert_eq!(runs.made_since("the files compared", "Capability"), Some(0));
        let then = at_the_run.runs().unwrap();
        assert_eq!(
            then.made_since("the files compared", "Requirement"),
            Some(0)
        );
    }

    #[test]
    fn an_imports_commit_clears_every_mark() {
        let design = design();
        let mut b = batch(&design);
        b.mark_ran("the files compared");
        b.commit().unwrap();
        let mut b = design
            .import_batch(Duration::from_secs(1), WriterFacts::nobody("a test"), false)
            .unwrap();
        b.put_imported_record(
            "Requirement",
            "req:a",
            props! {"name" => "A", "statement" => "A holds."},
            None,
        )
        .unwrap();
        b.commit().unwrap();
        let runs = design.view().runs().unwrap();
        assert_eq!(runs.ran_at("the files compared"), None);
    }
}
