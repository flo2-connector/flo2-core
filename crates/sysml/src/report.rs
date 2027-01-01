//! What the text does not hold, counted as the translation goes. Every record and every link of the design is counted once,
//! as written or as left out, and what a written one lost or changed on the way is counted beside it.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

/// How many ids a row names.
const NAMED: usize = 5;

/// What a translation left out, or wrote in another form.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Report {
    /// The records.
    pub records: Tally,
    /// The links.
    pub links: Tally,
    /// The fields of the records and links written whose values are not in the text, by type.
    pub fields_left_out: Vec<FieldLeftOut>,
    /// What was written, and not as the design has it: a need met in part, a limit in a unit the standard lacks.
    pub in_another_form: Vec<Row>,
    /// The records whose words, which are in the text, hold the name or the id of a person of the design.
    pub words_that_name_a_person: Option<Row>,
}

/// How many the design holds, how many of them the text holds, and the rest.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Tally {
    pub held: u64,
    pub written: u64,
    pub left_out: Vec<Row>,
}

/// Some records or links of one type, and what was done with them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Row {
    /// Their type.
    pub what: String,
    pub count: u64,
    /// Why they were left out, or how they were written.
    pub why: String,
    /// The first few, by id; a link as `from -> to`.
    pub first: Vec<String>,
}

/// A field whose values stayed behind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FieldLeftOut {
    /// The type of record or link.
    pub of: String,
    pub field: String,
    /// How many of them held a value.
    pub count: u64,
}

#[derive(Debug, Default)]
struct Rows(BTreeMap<(String, String), (u64, Vec<String>)>);

impl Rows {
    fn add(&mut self, what: &str, why: &str, count: u64, ids: impl IntoIterator<Item = String>) {
        let row = self.0.entry((what.into(), why.into())).or_default();
        row.0 += count;
        let room = NAMED.saturating_sub(row.1.len());
        row.1.extend(ids.into_iter().take(room));
    }

    fn done(self) -> Vec<Row> {
        self.0
            .into_iter()
            .map(|((what, why), (count, first))| Row {
                what,
                count,
                why,
                first,
            })
            .collect()
    }
}

/// The report while it is being made.
#[derive(Debug, Default)]
pub(crate) struct Counting {
    records: (u64, u64, Rows),
    links: (u64, u64, Rows),
    fields: BTreeMap<(String, String), u64>,
    otherwise: Rows,
    /// The names and ids of the design's people.
    pub(crate) people: BTreeSet<String>,
    naming: BTreeSet<String>,
}

impl Counting {
    pub(crate) fn record_written(&mut self) {
        self.records.0 += 1;
        self.records.1 += 1;
    }

    pub(crate) fn record_left_out(&mut self, record_type: &str, id: &str, why: &str) {
        self.records_left_out(record_type, 1, why, [id.to_string()]);
    }

    pub(crate) fn records_left_out(
        &mut self,
        record_type: &str,
        count: u64,
        why: &str,
        ids: impl IntoIterator<Item = String>,
    ) {
        self.records.0 += count;
        self.records.2.add(record_type, why, count, ids);
    }

    pub(crate) fn link_written(&mut self) {
        self.links.0 += 1;
        self.links.1 += 1;
    }

    pub(crate) fn link_left_out(&mut self, link: &graph::Link, why: &str) {
        self.links.0 += 1;
        self.links.2.add(&link.link_type, why, 1, [ends(link)]);
    }

    pub(crate) fn field_left_out(&mut self, of: &str, field: &str) {
        *self.fields.entry((of.into(), field.into())).or_default() += 1;
    }

    /// `id`, which was written, was written as `how` says.
    pub(crate) fn otherwise(&mut self, what: &str, how: &str, id: String) {
        self.otherwise.add(what, how, 1, [id]);
    }

    /// Words of the record `id` that are in the text: whether they name a person of the design.
    pub(crate) fn said(&mut self, id: &str, words: &str) {
        if self.people.iter().any(|p| words.contains(p.as_str())) {
            self.naming.insert(id.to_string());
        }
    }

    pub(crate) fn done(self) -> Report {
        let tally = |(held, written, left): (u64, u64, Rows)| Tally {
            held,
            written,
            left_out: left.done(),
        };
        Report {
            records: tally(self.records),
            links: tally(self.links),
            fields_left_out: self
                .fields
                .into_iter()
                .map(|((of, field), count)| FieldLeftOut { of, field, count })
                .collect(),
            in_another_form: self.otherwise.done(),
            words_that_name_a_person: (!self.naming.is_empty()).then(|| Row {
                what: "the words of a record".into(),
                count: self.naming.len() as u64,
                why: "People's records stay out of the text, and the words of these records name somebody: read them \
                      before you hand the file over."
                    .into(),
                first: self.naming.into_iter().take(NAMED).collect(),
            }),
        }
    }
}

/// A link, by its two ends.
pub(crate) fn ends(link: &graph::Link) -> String {
    format!("{} -> {}", link.from, link.to)
}
