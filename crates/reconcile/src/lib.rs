//! `reconcile`: one design compared with what the outside reports about the thing it describes.
//!
//! See `docs/modules.md`, `docs/interfaces/17-the-design-compared-with-what-the-outside-reports.md` and
//! `docs/detailed-design/14-reconcile.md` for what this module does and may use. It may use `graph` alone, and of
//! `graph` only the reading of a view: it opens no batch, writes nothing, opens no file, runs no test and reads
//! no clock.
//!
//! Build 5 step 12 states the module before it is built. It carries the module's read ask, [`Reads`], and no
//! comparison yet: the three tools the module does the work for (`reconcile_artifacts`,
//! `reconcile_verification`, `coverage_report`) arrive in steps 10, 13 and 14.

use graph::{GraphError, Link, Record, Stream};

/// The four reads the three comparisons make of a design, and no other (interface 17, section 3; agreed by the
/// owner on 2026-12-14). A comparison is written against this trait, so the compiler holds it to these four, and
/// a test's stand-in answers four asks from two lists it writes itself.
///
/// Everything that answers `graph`'s read ask answers this one (the `impl` below), so a handler passes the view
/// it holds, wrapped or not in a read counter or a stop signal.
pub trait Reads {
    /// One record by its type and id, or `None`.
    fn record(&self, record_type: &str, id: &str) -> Result<Option<Record>, GraphError>;

    /// The records of one type, as a stream, in id order.
    fn records_of_type(&self, record_type: &str) -> Result<Stream<'_, Record>, GraphError>;

    /// The links out of a record, of one link type.
    fn links_out(&self, id: &str, link_type: &str) -> Result<Stream<'_, Link>, GraphError>;

    /// The links into a record, of one link type.
    fn links_in(&self, id: &str, link_type: &str) -> Result<Stream<'_, Link>, GraphError>;
}

impl<R: graph::Reader + ?Sized> Reads for R {
    fn record(&self, record_type: &str, id: &str) -> Result<Option<Record>, GraphError> {
        graph::Reader::record(self, record_type, id)
    }

    fn records_of_type(&self, record_type: &str) -> Result<Stream<'_, Record>, GraphError> {
        graph::Reader::records_of_type(self, record_type)
    }

    fn links_out(&self, id: &str, link_type: &str) -> Result<Stream<'_, Link>, GraphError> {
        graph::Reader::links_out(self, id, Some(link_type))
    }

    fn links_in(&self, id: &str, link_type: &str) -> Result<Stream<'_, Link>, GraphError> {
        graph::Reader::links_in(self, id, Some(link_type))
    }
}

#[cfg(test)]
mod tests {
    use graph::Properties;

    use super::*;

    /// A stand-in for a read view: two lists the test writes, and nothing below them. No store is opened.
    #[derive(Debug, Default)]
    struct TwoLists {
        records: Vec<Record>,
        links: Vec<Link>,
    }

    impl TwoLists {
        fn with_record(mut self, record_type: &str, id: &str) -> Self {
            self.records.push(Record {
                record_type: record_type.to_string(),
                id: id.to_string(),
                properties: Properties::default(),
            });
            self
        }

        fn with_link(mut self, link_type: &str, from: &str, to: &str) -> Self {
            self.links.push(Link {
                link_type: link_type.to_string(),
                from: from.to_string(),
                to: to.to_string(),
                properties: Properties::default(),
            });
            self
        }
    }

    // Written out in full, not through `graph`'s read ask: this is the whole of what a stand-in must answer.
    impl Reads for TwoLists {
        fn record(&self, record_type: &str, id: &str) -> Result<Option<Record>, GraphError> {
            Ok(self
                .records
                .iter()
                .find(|r| r.record_type == record_type && r.id == id)
                .cloned())
        }

        fn records_of_type(&self, record_type: &str) -> Result<Stream<'_, Record>, GraphError> {
            let mut found: Vec<Record> = self
                .records
                .iter()
                .filter(|r| r.record_type == record_type)
                .cloned()
                .collect();
            found.sort_by(|a, b| a.id.cmp(&b.id));
            Ok(Box::new(found.into_iter().map(Ok)))
        }

        fn links_out(&self, id: &str, link_type: &str) -> Result<Stream<'_, Link>, GraphError> {
            Ok(Box::new(
                self.links
                    .iter()
                    .filter(move |l| l.from == id && l.link_type == link_type)
                    .cloned()
                    .map(Ok)
                    .collect::<Vec<_>>()
                    .into_iter(),
            ))
        }

        fn links_in(&self, id: &str, link_type: &str) -> Result<Stream<'_, Link>, GraphError> {
            Ok(Box::new(
                self.links
                    .iter()
                    .filter(move |l| l.to == id && l.link_type == link_type)
                    .cloned()
                    .map(Ok)
                    .collect::<Vec<_>>()
                    .into_iter(),
            ))
        }
    }

    /// What a comparison will be handed: anything that answers the four reads.
    fn ids_of(reads: &dyn Reads, record_type: &str) -> Vec<String> {
        reads
            .records_of_type(record_type)
            .unwrap()
            .map(|r| r.unwrap().id)
            .collect()
    }

    #[test]
    fn a_stand_in_of_two_lists_answers_the_four_reads_with_no_store() {
        let design = TwoLists::default()
            .with_record("Artifact", "art:b")
            .with_record("Artifact", "art:a")
            .with_record("Verification", "ver:x")
            .with_link("REALIZES", "art:a", "cap:one")
            .with_link("IMPLEMENTS", "art:a", "ver:x")
            .with_link("IMPLEMENTS", "art:b", "ver:x");

        assert_eq!(ids_of(&design, "Artifact"), ["art:a", "art:b"]);
        assert!(
            Reads::record(&design, "Artifact", "art:a")
                .unwrap()
                .is_some()
        );
        assert!(
            Reads::record(&design, "Verification", "art:a")
                .unwrap()
                .is_none()
        );

        let out: Vec<String> = Reads::links_out(&design, "art:a", "REALIZES")
            .unwrap()
            .map(|l| l.unwrap().to)
            .collect();
        assert_eq!(out, ["cap:one"]);

        let into: Vec<String> = Reads::links_in(&design, "ver:x", "IMPLEMENTS")
            .unwrap()
            .map(|l| l.unwrap().from)
            .collect();
        assert_eq!(into, ["art:a", "art:b"]);
    }

    /// Everything that answers `graph`'s read ask answers the four reads: this compiles, and that is the check.
    #[allow(dead_code)]
    fn a_reader_of_graph_is_handed_on_as_it_is<R: graph::Reader>(view: &R) -> &dyn Reads {
        view
    }
}
