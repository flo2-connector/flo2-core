//! The hidden characters of a document, taken out as it is imported (detailed design 8, file `clean.rs`; interface
//! 11, section 4, rule 7): `graph`'s cleaning, the one every other write's text goes through, over each text a
//! record's or a link's properties hold, with what was taken out, of which kind and from which fields.
//!
//! An id is never cleaned: the cleaned id would name another record. The schema says which texts are ids, so nothing is
//! guessed: a record's own, a link's two ends, the design's where an empty design would take it, and each property
//! declared to name a record. One that holds a hidden character is a fault of the import.
//!
//! reflow2 0.105.0 stores a document as given and reports what it holds (`write_sanitize::scan_export`); the fields are
//! named here as it names them, the paths `node <id>.<property>` and `edge <from> <type> <to>.<property>` among them.

use std::borrow::Cow;
use std::collections::BTreeMap;

use graph::{Properties, SanitizeReport, Value, sanitize_text};
use schema::PropertyDef;
use serde::Serialize;

/// At most this many fields are named; the rest are counted.
const FIELDS_SHOWN: usize = 20;

/// What an import took out of a document's texts, or a check would.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HiddenCharacters {
    /// The fields they were taken from, the first [`FIELDS_SHOWN`] in the document's order.
    pub fields: Vec<String>,
    /// How many more fields held one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fields_not_shown: Option<usize>,
    /// How many, by kind.
    pub found: SanitizeReport,
    /// What was done, and what it means for the document.
    pub note: String,
}

/// What has been taken out so far in one import.
#[derive(Debug, Default)]
pub(crate) struct Taken {
    report: SanitizeReport,
    fields: Vec<String>,
    more: usize,
}

impl Taken {
    /// Take the hidden characters out of every text `properties` holds, at any depth. `path` names the record or link.
    pub(crate) fn clean(&mut self, path: &str, properties: &mut Properties) {
        for (name, value) in properties.iter_mut() {
            self.clean_value(value, &|| format!("{path}.{name}"));
        }
    }

    fn clean_value(&mut self, value: &mut Value, at: &dyn Fn() -> String) {
        match value {
            Value::String(text) => {
                if let (Cow::Owned(clean), found) = sanitize_text(text) {
                    *text = clean;
                    self.report.merge(&found);
                    if self.fields.len() < FIELDS_SHOWN {
                        self.fields.push(at());
                    } else {
                        self.more += 1;
                    }
                }
            }
            Value::List(items) => {
                for (i, item) in items.iter_mut().enumerate() {
                    self.clean_value(item, &|| format!("{}[{i}]", at()));
                }
            }
            Value::Map(map) => {
                for (name, item) in map.iter_mut() {
                    self.clean_value(item, &|| format!("{}.{name}", at()));
                }
            }
            _ => {}
        }
    }

    /// What the reply says of it; `None` when nothing was hidden.
    pub(crate) fn said(self, check_only: bool) -> Option<HiddenCharacters> {
        if self.report.is_clean() {
            return None;
        }
        let what = self.report.describe();
        let done = if check_only {
            format!(
                "The import would take the hidden characters out before anything is stored: {what}."
            )
        } else {
            format!("Hidden characters were removed before this was stored: {what}.")
        };
        Some(HiddenCharacters {
            fields: self.fields,
            fields_not_shown: (self.more > 0).then_some(self.more),
            found: self.report,
            note: format!(
                "{done} They make text read differently to a person than to a machine, so flo2-core stores none of \
                 them; the zero-width joiner emoji use is kept. So an export of these records does not come back \
                 byte for byte as this document, and its content hash is another."
            ),
        })
    }
}

/// Why an id that holds a hidden character is a fault, `what` saying which id; `None` when it holds none.
pub(crate) fn hidden_in_an_id(what: &str, id: &str) -> Option<String> {
    let (clean, found) = sanitize_text(id);
    (!found.is_clean()).then(|| {
        format!(
            "{what} holds {} ({:?} once they are removed). An id is never cleaned, because the cleaned id would name a \
             different node from the one the document names, and the two read the same: take them out of the document \
             and import it again",
            found.describe(),
            clean
        )
    })
}

/// The same for each property `defs` declares to name a record.
pub(crate) fn hidden_in_a_named_id(
    defs: &BTreeMap<String, PropertyDef>,
    properties: &Properties,
) -> Vec<String> {
    let naming = defs
        .iter()
        .filter(|(_, def)| def.node_ref || def.twin_of.is_some());
    naming
        .filter_map(|(name, _)| {
            let named = properties.get(name)?.as_str()?;
            hidden_in_an_id(&format!("`{name}`, which names a node,"), named)
        })
        .collect()
}
