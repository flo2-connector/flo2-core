//! The artifact unit (detailed design 6, section 2, the row "artifact and checksums"): a component's built
//! reading, and, in its two parts, registering a file ([`register`]) and its checksum ([`checksums`]).
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/arrival.rs` (`component_build`, `ComponentBuild`,
//! `BuiltReading`, `BuildState`, `is_built_status`) and `detect.rs` (`direct_build_evidence`). How much of
//! a component the design shows built is worked out when the record is read and never stored: the
//! component's `status` stays the owner's record, and the reading is served beside it. Interface 4,
//! section 7 lists it among what is worked out when a record is read in full. No kind registers a read
//! rule with `graph` yet, so `tools` calls this directly, as it calls the decision unit's
//! [`crate::decision::discontinued`].

pub mod checksums;
pub mod drift;
pub mod register;

use graph::{CommitView, Reader, Value};
use schema::names;
use serde::Serialize;
use views::{Kept, Results, ViewsError};

/// Whether a status says the thing is built: `realized` or `verified` (reflow2's `is_built_status`, the
/// one clause every arrival reads).
pub fn is_built_status(status: Option<&str>) -> bool {
    matches!(status, Some("realized" | "verified"))
}

/// What a component's build evidence reads as. Deliberately not the stored status's words: this is
/// worked out, the status is the owner's record, and a reader must never mistake one for the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BuildState {
    /// There is built evidence, and every live capability allocated to it is built (or it hosts none,
    /// and a realized file or a passing check of its own shows it built).
    Built,
    /// There is built evidence, and a live capability allocated to it is not built yet.
    PartlyBuilt,
    /// No built evidence at all.
    NotBuilt,
}

/// The evidence behind a component's reading, by id, each list sorted. Every list is one hop and
/// direct: a capability counts by its own status, a file only when its own status says it is built, a
/// check only when it passes. Nothing is read from a contained component, and a withdrawn capability,
/// file or check is not counted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ComponentBuild {
    /// The live capabilities `ALLOCATED_TO` it.
    pub capabilities_allocated: Vec<String>,
    /// Of those, the ones that are built.
    pub capabilities_built: Vec<String>,
    /// Live artifacts that `REALIZES` it whose own status is built.
    pub files_built: Vec<String>,
    /// Live verifications at `passing` that `VERIFIES` it.
    pub checks_passing: Vec<String>,
}

/// What a reader is served as `built_reading`: the reading and the evidence counted. The ids stay behind
/// `get_node` with `include_edges`, so a listing of every component stays small.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct BuiltReading {
    pub reads_as: BuildState,
    pub capabilities_allocated: usize,
    pub capabilities_built: usize,
    pub files_built: usize,
    pub checks_passing: usize,
}

/// A record linked to a component that no accepted decision has withdrawn: its id, and its own status if it has one.
pub type Evidence = (String, Option<String>);

impl ComponentBuild {
    /// The evidence of a component, of the capabilities allocated to it, the artifacts that realize it and the
    /// verifications that verify it. Those withdrawn are the caller's to leave out.
    pub fn of(capabilities: Vec<Evidence>, files: Vec<Evidence>, checks: Vec<Evidence>) -> Self {
        let ids = |of: &[Evidence], counts: fn(Option<&str>) -> bool| {
            let mut ids: Vec<String> = of
                .iter()
                .filter(|(_, status)| counts(status.as_deref()))
                .map(|(id, _)| id.clone())
                .collect();
            ids.sort();
            ids.dedup();
            ids
        };
        ComponentBuild {
            capabilities_allocated: ids(&capabilities, |_| true),
            capabilities_built: ids(&capabilities, is_built_status),
            files_built: ids(&files, is_built_status),
            checks_passing: ids(&checks, |status| status == Some("passing")),
        }
    }

    /// Whether anything at all is shown built.
    pub fn has_evidence(&self) -> bool {
        !(self.capabilities_built.is_empty()
            && self.files_built.is_empty()
            && self.checks_passing.is_empty())
    }

    /// The reading: built, partly built or not built.
    pub fn state(&self) -> BuildState {
        if !self.has_evidence() {
            BuildState::NotBuilt
        } else if self.capabilities_built.len() < self.capabilities_allocated.len() {
            BuildState::PartlyBuilt
        } else {
            BuildState::Built
        }
    }

    /// The reading with its evidence counted, as served.
    pub fn reading(&self) -> BuiltReading {
        BuiltReading {
            reads_as: self.state(),
            capabilities_allocated: self.capabilities_allocated.len(),
            capabilities_built: self.capabilities_built.len(),
            files_built: self.files_built.len(),
            checks_passing: self.checks_passing.len(),
        }
    }
}

fn status_of(
    view: &dyn Reader,
    record_type: &str,
    id: &str,
) -> Result<Option<Option<String>>, ViewsError> {
    Ok(view.record(record_type, id)?.map(|r| {
        r.properties
            .get("status")
            .and_then(Value::as_str)
            .map(str::to_string)
    }))
}

/// The ids at the far end of the links of `link_type` into `id`, whose record is not withdrawn.
fn live_sources(
    views: &dyn Kept,
    view: &dyn Reader,
    id: &str,
    link_type: &str,
) -> Result<Vec<String>, ViewsError> {
    let mut out = Vec::new();
    for link in view.links_in(id, Some(link_type))? {
        let from = link?.from;
        if !views.is_withdrawn(&from)? {
            out.push(from);
        }
    }
    Ok(out)
}

/// How much of component `component_id` the design shows built, as of `view`'s commit. An unknown id
/// reads as not built. `views` is the kept results of that same view (`Views::of`), and `view` any reader of it.
pub fn component_build(
    views: &dyn Kept,
    view: &dyn Reader,
    component_id: &str,
) -> Result<ComponentBuild, ViewsError> {
    let evidence = |link_type: &str, record_type: &str| -> Result<Vec<Evidence>, ViewsError> {
        let mut found = Vec::new();
        for from in live_sources(views, view, component_id, link_type)? {
            if let Some(status) = status_of(view, record_type, &from)? {
                found.push((from, status));
            }
        }
        Ok(found)
    };
    Ok(ComponentBuild::of(
        evidence(names::link::ALLOCATED_TO, names::record::CAPABILITY)?,
        evidence(names::link::REALIZES, names::record::ARTIFACT)?,
        evidence(names::link::VERIFIES, names::record::VERIFICATION)?,
    ))
}

/// The reading served as `built_reading` on a component.
pub fn built_reading(
    views: &dyn Results,
    view: &dyn CommitView,
    component_id: &str,
) -> Result<BuiltReading, ViewsError> {
    Ok(component_build(&*views.kept_of(view), view, component_id)?.reading())
}
