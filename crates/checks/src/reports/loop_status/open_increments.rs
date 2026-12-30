//! The open increments as `loop_status` and `graph_report` show them: the shapes of their field `open_increments`, how
//! many of them are listed, and the lines a document gives them. Which increments are open and what of each is done is
//! read by the module `planning`, which answers [`crate::plans::ReadsPlans`].
//!
//! Drawn from reflow2 0.105.0's `open_increments.rs` (`OpenIncrement`, `OpenIncrements`, `listed`, `counts_line`), with
//! its words. `graph_report` names them by id (`by_id`) and lists them as a document (`OpenIncrement::line`).

use serde::{Serialize, Serializer};

use crate::shown::cut_name;

/// How many open increments `loop_status` lists.
pub const OPEN_INCREMENTS_LISTED: usize = 10;

/// The signal of an increment whose work is all delivered.
pub const DONE_BUT_NOT_CLOSED: &str = "done_but_not_closed";
/// The signal of an increment a later one has overtaken.
pub const OVERTAKEN: &str = "overtaken";
/// The signal of an increment with nothing still intended scheduled for it.
pub const EMPTY: &str = "empty";

/// How the list is to be read.
pub const READS: &str = "Oldest first. `changes_since_it_moved` counts the design's recorded changes, \
     newest first, back to the last one that named anything scheduled for the increment, or \
     something that delivers it; `never` means none did. Nothing here is called stalled.";

/// How many recorded changes have passed since an increment moved, or that none named it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SinceMoved {
    /// That many.
    Changes(usize),
    /// No recorded change named anything scheduled for it.
    Never,
}

impl Serialize for SinceMoved {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            SinceMoved::Changes(n) => s.serialize_u64(*n as u64),
            SinceMoved::Never => s.serialize_str("never"),
        }
    }
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

/// One open increment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OpenIncrement {
    /// The epoch.
    pub epoch_id: String,
    /// Its name, cut when listed.
    pub name: String,
    /// Whether the name was cut.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub name_cut: bool,
    /// How many items are scheduled for it.
    pub scheduled: usize,
    /// How many of them are delivered.
    pub delivered: usize,
    /// How many of them were withdrawn: a question by its status, and any item by an accepted decision.
    #[serde(skip_serializing_if = "is_zero")]
    pub withdrawn: usize,
    /// How many of them are requirements marked `dropped`, and not withdrawn.
    #[serde(skip_serializing_if = "is_zero")]
    pub dropped: usize,
    /// How many of them would read delivered if what satisfies them were all of it, and nobody has said so. This and the
    /// next two are flo2-core's own (interface 10, section 11), each absent when it is none.
    #[serde(skip_serializing_if = "is_zero")]
    pub not_said: usize,
    /// How many of them are covered in part by what is built.
    #[serde(skip_serializing_if = "is_zero")]
    pub in_part: usize,
    /// How many of the delivered rest on a check that says what it did not show.
    #[serde(skip_serializing_if = "is_zero")]
    pub on_a_check_that_shows_less: usize,
    /// Its signals.
    pub signals: Vec<&'static str>,
    /// The arrived epoch that overtook it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overtaken_by: Option<String>,
    /// How many recorded changes have passed since it moved.
    pub changes_since_it_moved: SinceMoved,
    /// Whether that count rests on a change with no recorded time, so is a floor.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub or_more: bool,
    /// Why it never moved.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why_never: Option<&'static str>,
    /// How many epochs it precedes.
    pub precedes: usize,
    /// How many epochs precede it.
    pub preceded_by: usize,
}

impl OpenIncrement {
    /// The increment in one line, as `graph_report`'s document lists it (reflow2's `line`).
    pub fn line(&self) -> String {
        let mut s = format!(
            "`{}` {}: {} of {} scheduled delivered",
            self.epoch_id, self.name, self.delivered, self.scheduled
        );
        if self.withdrawn > 0 {
            s.push_str(&format!(", {} withdrawn", self.withdrawn));
        }
        if self.dropped > 0 {
            s.push_str(&format!(", {} dropped", self.dropped));
        }
        for (n, says) in [
            (
                self.not_said,
                "not said: its link does not say how much it covers",
            ),
            (self.in_part, "covered in part"),
            (
                self.on_a_check_that_shows_less,
                "of the delivered on a check that says what it did not show",
            ),
        ] {
            if n > 0 {
                s.push_str(&format!(", {n} {says}"));
            }
        }
        for signal in &self.signals {
            match *signal {
                DONE_BUT_NOT_CLOSED => s.push_str("; done but not closed"),
                OVERTAKEN => s.push_str(&format!(
                    "; overtaken ({} has arrived)",
                    self.overtaken_by.as_deref().unwrap_or("a later epoch")
                )),
                _ => s.push_str(&format!(
                    "; empty (it precedes {} epoch(s), {} precede it)",
                    self.precedes, self.preceded_by
                )),
            }
        }
        match self.changes_since_it_moved {
            SinceMoved::Changes(n) => s.push_str(&format!(
                "; {n}{} change(s) since it moved",
                if self.or_more { " or more" } else { "" }
            )),
            SinceMoved::Never => s.push_str("; never moved"),
        }
        s
    }
}

/// One open increment, named by id (reflow2's `IncrementId`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IncrementId {
    /// The planned epoch.
    pub epoch_id: String,
}

/// Every count of the open increments, and the oldest few by id only (reflow2's `OpenIncrementsById`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OpenIncrementsById {
    /// How many are open.
    pub open: usize,
    /// How many are done but not closed.
    pub done_but_not_closed: usize,
    /// How many are overtaken.
    pub overtaken: usize,
    /// How many are empty.
    pub empty: usize,
    /// How many show no signal.
    pub no_signal: usize,
    /// How many never moved.
    pub never_moved: usize,
    /// How many epochs their owner deferred.
    #[serde(skip_serializing_if = "is_zero")]
    pub deferred: usize,
    /// How many changes the design records.
    pub changes_recorded: usize,
    /// How many of those have no recorded time.
    pub changes_with_no_recorded_time: usize,
    /// How many open increments have no recorded time.
    pub increments_with_no_recorded_time: usize,
    /// The oldest, by id.
    pub increments: Vec<IncrementId>,
    /// Where they are listed in full, when any is open.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_list: Option<String>,
}

/// Every open increment, with the counts.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct OpenIncrements {
    /// How many are open.
    pub open: usize,
    /// How many are done but not closed.
    pub done_but_not_closed: usize,
    /// How many are overtaken.
    pub overtaken: usize,
    /// How many are empty.
    pub empty: usize,
    /// How many show no signal.
    pub no_signal: usize,
    /// How many never moved.
    pub never_moved: usize,
    /// How many epochs their owner deferred.
    #[serde(skip_serializing_if = "is_zero")]
    pub deferred: usize,
    /// How many changes the design records.
    pub changes_recorded: usize,
    /// How many of those have no recorded time.
    pub changes_with_no_recorded_time: usize,
    /// How many open increments have no recorded time.
    pub increments_with_no_recorded_time: usize,
    /// The increments, oldest first.
    pub increments: Vec<OpenIncrement>,
    /// How to read them, when any is open.
    #[serde(skip_serializing_if = "str::is_empty")]
    pub reads: &'static str,
    /// Where the rest are listed, when the list was cut.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_list: Option<String>,
}

impl OpenIncrements {
    /// At most `at_most` of them, each name cut to size.
    pub fn listed(&self, at_most: usize) -> OpenIncrements {
        let mut view = self.clone();
        view.increments.truncate(at_most);
        for i in &mut view.increments {
            if let Some(cut) = cut_name(&i.name) {
                i.name = cut;
                i.name_cut = true;
            }
        }
        if self.open > view.increments.len() {
            view.full_list = Some(format!(
                "graph_report with include_open_increments: true lists all {}.",
                self.open
            ));
        }
        view
    }

    /// Every count, and the `at_most` oldest by id only: what `graph_report`'s JSON carries unless every one is
    /// asked for (reflow2's `by_id`).
    pub fn by_id(&self, at_most: usize) -> OpenIncrementsById {
        OpenIncrementsById {
            open: self.open,
            done_but_not_closed: self.done_but_not_closed,
            overtaken: self.overtaken,
            empty: self.empty,
            no_signal: self.no_signal,
            never_moved: self.never_moved,
            deferred: self.deferred,
            changes_recorded: self.changes_recorded,
            changes_with_no_recorded_time: self.changes_with_no_recorded_time,
            increments_with_no_recorded_time: self.increments_with_no_recorded_time,
            increments: self
                .increments
                .iter()
                .take(at_most)
                .map(|i| IncrementId {
                    epoch_id: i.epoch_id.clone(),
                })
                .collect(),
            full_list: (self.open > 0).then(|| {
                format!(
                    "graph_report with include_open_increments: true lists all {} in full.",
                    self.open
                )
            }),
        }
    }

    /// The counts, in a line.
    pub(crate) fn counts_line(&self) -> String {
        let mut line = format!(
            "{} open increment(s) (planned and never closed): {} done but not closed, {} \
             overtaken, {} empty",
            self.open, self.done_but_not_closed, self.overtaken, self.empty
        );
        if self.deferred > 0 {
            line.push_str(&format!(
                "; {} deferred by their owner (closed for now, not listed)",
                self.deferred
            ));
        }
        line
    }
}
