//! What the records of one design name of other designs, for adding up which designs of a hub are tied together (interface
//! 10, section 11, "`loop_status`: the reply field `designs_tied`"; detailed design 9).
//!
//! A record names another design by a pull request or an issue of its repository ([`checks::reports::pull_requests`]), by the id of
//! a record of it, or by a link to the pin or a reference kept of it. Which design a repository or an id belongs to is not
//! known here: one design does not pin every other, and its hub does. So what the text says is handed on as it stands, and
//! [`crate::tied`] says whose it is. It is read of an open design, and of the records of an export, which nobody opens, by one rule.
//! reflow2 0.105.0 has none of this.

use std::collections::{BTreeMap, BTreeSet};

use checks::reports::named_in_text::written_as_ids;
use checks::reports::pull_requests::{self, Asked};
use checks::{ChecksError, is_an_acknowledgement};
use graph::{Properties, Reader, Value};
use kinds::common::design_reference::{design_of_reference, is_of_the_design_itself};
use kinds::common::pin::{Pin, stated};

/// A record, and what it names outside its own design.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NamesOthers {
    pub id: String,
    /// What it is called; its id when it has no name.
    pub name: String,
    /// The pull requests and issues its text names, each once, in order.
    pub requests: Vec<Asked>,
    /// What its text holds that is written as an id and is no record's of its own design, each once.
    pub ids: BTreeSet<String>,
    /// The designs it is linked to, by a pin or by a reference to a record there.
    pub linked: BTreeSet<String>,
}

/// The designs each record is linked to, by the record's id.
type Linked = BTreeMap<String, BTreeSet<String>>;

/// Whether a record is work of its own design: not a person, not a pin or a reference, which stand for what is elsewhere, and
/// not what was kept of another record.
pub fn is_its_own_work(record_type: &str, id: &str) -> bool {
    is_of_the_design_itself(record_type) && !is_an_acknowledgement(id)
}

/// What one record names, or none. `is_here` says whether an id is a record's of its own design.
fn read(
    (record_type, id, properties): (&str, &str, &Properties),
    linked: &mut Linked,
    is_here: &dyn Fn(&str) -> bool,
) -> Option<NamesOthers> {
    if !is_its_own_work(record_type, id) {
        return None;
    }
    let mut found = NamesOthers {
        linked: linked.remove(id).unwrap_or_default(),
        ..NamesOthers::default()
    };
    for value in properties.values() {
        let Value::String(text) = value else { continue };
        for asked in pull_requests::asked(text) {
            if !found.requests.contains(&asked) {
                found.requests.push(asked);
            }
        }
        if text.contains(':') {
            for written in written_as_ids(text) {
                if !found.ids.contains(written) && !is_here(written) {
                    found.ids.insert(written.to_string());
                }
            }
        }
    }
    if found.requests.is_empty() && found.ids.is_empty() && found.linked.is_empty() {
        return None;
    }
    found.id = id.to_string();
    let name = properties.get("name").and_then(Value::as_str);
    found.name = name.unwrap_or(id).to_string();
    Some(found)
}

/// What the records of an open design name of others, in order of id: `here` is the type of every record it holds, by id, and `pins`
/// the designs it pins. Stopped when `until` is past, since a part of the answer would read as the whole.
pub fn of_the_design(
    view: &dyn Reader,
    here: &BTreeMap<String, String>,
    pins: &[Pin],
    until: checks::Until,
) -> Result<Vec<NamesOthers>, ChecksError> {
    let mut stands_for: BTreeMap<String, String> = BTreeMap::new();
    for pin in pins {
        if let Some(design) = stated(&pin.graph_id) {
            stands_for.insert(pin.id.clone(), design.trim().to_string());
        }
    }
    for id in here.keys() {
        if let Some(design) = design_of_reference(id) {
            stands_for.insert(id.clone(), design.to_string());
        }
    }
    let mut linked = Linked::new();
    for (id, design) in &stands_for {
        for link in view.links_in(id, None)? {
            linked.entry(link?.from).or_default().insert(design.clone());
        }
        for link in view.links_out(id, None)? {
            linked.entry(link?.to).or_default().insert(design.clone());
        }
    }
    let mut found = Vec::new();
    for (id, record_type) in here {
        if until.is_past() {
            return Err(ChecksError::Stopped);
        }
        if !is_its_own_work(record_type, id) {
            continue;
        }
        if let Some(of) = view.record(record_type, id)? {
            let one = (record_type.as_str(), id.as_str(), &of.properties);
            found.extend(read(one, &mut linked, &|id| here.contains_key(id)));
        }
    }
    Ok(found)
}

/// What the records of an export name of others, in the order the export gives them: `records` each as its type, its id and
/// its properties, `ids` every id among them, `pins` the designs it pins, and `links` the two ends of each link.
pub fn of_the_records<'a>(
    records: impl Iterator<Item = (&'a str, &'a str, &'a Properties)>,
    ids: &BTreeSet<String>,
    pins: &[Pin],
    links: impl Iterator<Item = (&'a str, &'a str)>,
) -> Vec<NamesOthers> {
    let pinned: BTreeMap<&str, &str> = pins
        .iter()
        .filter_map(|pin| Some((pin.id.as_str(), stated(&pin.graph_id)?.trim())))
        .collect();
    let stands_for = |id: &'a str| {
        let pinned = pinned.get(id).copied();
        pinned
            .or_else(|| design_of_reference(id))
            .map(str::to_string)
    };
    let mut linked = Linked::new();
    for (from, to) in links {
        for (one, other) in [(from, to), (to, from)] {
            if let Some(design) = stands_for(other) {
                linked.entry(one.to_string()).or_default().insert(design);
            }
        }
    }
    records
        .filter_map(|one| read(one, &mut linked, &|id| ids.contains(id)))
        .collect()
}
