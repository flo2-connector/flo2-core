//! A record's neighbours (detailed design 4, `neighbours.rs`; interface 14, section 2): the links into and out of one
//! record, read from the view's keys on each ask, optionally along chosen link types (added 2026-12-05, detailed
//! design 5).
//!
//! Choice V2: no in-memory copy of the links is kept, so the ask holds no state and builds nothing. Each link type
//! asked for is narrowed by the key, not after the read (interface 3, section 3); with no link types, a record's
//! links are one scan of each direction.
//!
//! Each neighbour carries the whole link as `graph` reads it, its properties included, because `get_node`'s
//! `include_edges` lists each link with its own properties (reflow2 0.105.0 `crates/reflow2-core/src/node_edges.rs`).
//! The type of the record at the other end is not carried: `graph`'s link keys hold the two ids and not their types
//! (detailed design 3, choice G1), so it is never known without a read of that record.
//!
//! The order is reflow2 0.105.0's for a search hit's linked records (`crates/reflow2-core/src/search.rs`,
//! `linked_records`): the links out first, then by link type, then by the id at the other end.

use graph::{Link, Reader};

use crate::ViewsError;

/// Which way a link runs, seen from the record asked about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Direction {
    /// The record is the link's `from` end: *record LINK other*.
    Out,
    /// The record is the link's `to` end: *other LINK record*.
    In,
}

impl Direction {
    /// The word reflow2 writes for it: `out` or `in`.
    pub fn word(self) -> &'static str {
        match self {
            Direction::Out => "out",
            Direction::In => "in",
        }
    }
}

/// One record linked to the record asked about: the link, as `graph` reads it, and its direction.
#[derive(Debug, Clone, PartialEq)]
pub struct Neighbour {
    /// The link: its type, both ends and its properties.
    pub link: Link,
    /// Which way it runs from the record asked about.
    pub direction: Direction,
}

impl Neighbour {
    /// The link's type.
    pub fn link_type(&self) -> &str {
        &self.link.link_type
    }

    /// The id of the record at the other end.
    pub fn other(&self) -> &str {
        match self.direction {
            Direction::Out => &self.link.to,
            Direction::In => &self.link.from,
        }
    }
}

/// The records linked to `id` as of `reader`'s commit: every link out of it and into it, or only those of
/// `link_types` when they are given. Out first, then by link type, then by the id at the other end.
///
/// Read through `graph`'s [`Reader`], so a view or a batch can be asked; a read counter or a stop signal put around
/// the view counts and stops these reads as it does any other.
pub fn neighbours<R: Reader + ?Sized>(
    reader: &R,
    id: &str,
    link_types: Option<&[String]>,
) -> Result<Vec<Neighbour>, ViewsError> {
    let mut out = Vec::new();
    match link_types {
        None => read_both(reader, id, None, &mut out)?,
        Some(types) => {
            for link_type in types {
                read_both(reader, id, Some(link_type), &mut out)?;
            }
        }
    }
    out.sort_by(|a, b| {
        a.direction
            .cmp(&b.direction)
            .then_with(|| a.link.link_type.cmp(&b.link.link_type))
            .then_with(|| a.other().cmp(b.other()))
    });
    Ok(out)
}

fn read_both<R: Reader + ?Sized>(
    reader: &R,
    id: &str,
    link_type: Option<&str>,
    out: &mut Vec<Neighbour>,
) -> Result<(), ViewsError> {
    for link in reader.links_out(id, link_type)? {
        out.push(Neighbour {
            link: link?,
            direction: Direction::Out,
        });
    }
    for link in reader.links_in(id, link_type)? {
        out.push(Neighbour {
            link: link?,
            direction: Direction::In,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use graph::{Design, Expect, ReadCounter, ReadKind, WriterFacts, props};

    use super::*;

    fn design() -> Design {
        let design = Design::in_memory(schema::the_schema(), "0123456789abcdef", "test").unwrap();
        let mut b = design
            .batch(Duration::from_secs(1), WriterFacts::nobody("a test"))
            .unwrap();
        for id in ["req:a", "req:b", "req:c", "req:d"] {
            b.put_record(
                "Requirement",
                id,
                props! {"name" => id, "statement" => "It holds."},
                Expect::New,
            )
            .unwrap();
        }
        b.put_link(
            "DEPENDS_ON",
            "Requirement",
            "req:a",
            "Requirement",
            "req:c",
            props! {"input" => "c first"},
        )
        .unwrap();
        b.put_link(
            "DEPENDS_ON",
            "Requirement",
            "req:a",
            "Requirement",
            "req:b",
            props! {},
        )
        .unwrap();
        b.put_link(
            "CONTRADICTS",
            "Requirement",
            "req:a",
            "Requirement",
            "req:d",
            props! {},
        )
        .unwrap();
        b.put_link(
            "DEPENDS_ON",
            "Requirement",
            "req:d",
            "Requirement",
            "req:a",
            props! {},
        )
        .unwrap();
        b.commit().unwrap();
        design
    }

    fn lines(found: &[Neighbour]) -> Vec<String> {
        found
            .iter()
            .map(|n| format!("{} {} {}", n.direction.word(), n.link_type(), n.other()))
            .collect()
    }

    #[test]
    fn a_records_neighbours_come_out_first_then_by_link_type_then_by_the_other_id() {
        let design = design();
        let found = neighbours(&design.view(), "req:a", None).unwrap();
        assert_eq!(
            lines(&found),
            [
                "out CONTRADICTS req:d",
                "out DEPENDS_ON req:b",
                "out DEPENDS_ON req:c",
                "in DEPENDS_ON req:d",
            ]
        );
        let to_c = found.iter().find(|n| n.other() == "req:c").unwrap();
        assert_eq!(
            to_c.link.properties.get("input"),
            Some(&graph::Value::String("c first".into())),
            "each neighbour carries the link's own properties"
        );
    }

    #[test]
    fn neighbours_along_chosen_link_types_are_narrowed_by_the_key() {
        let design = design();
        let counter = ReadCounter::new();
        let view = design.view().with_counter(counter.clone());
        let found = neighbours(&view, "req:a", Some(&["DEPENDS_ON".to_string()])).unwrap();
        assert_eq!(
            lines(&found),
            [
                "out DEPENDS_ON req:b",
                "out DEPENDS_ON req:c",
                "in DEPENDS_ON req:d"
            ]
        );
        assert_eq!(
            (
                counter.get(ReadKind::LinksOut),
                counter.get(ReadKind::LinksIn)
            ),
            (1, 1),
            "one narrowed read each way for the one link type, and nothing else read"
        );
        assert_eq!(counter.total(), 2);
        assert!(
            neighbours(&view, "req:b", Some(&["CONTRADICTS".to_string()]))
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn a_batch_is_asked_as_a_view_is_and_sees_its_own_links() {
        let design = design();
        let mut b = design
            .batch(Duration::from_secs(1), WriterFacts::nobody("a test"))
            .unwrap();
        b.put_link(
            "CONTRADICTS",
            "Requirement",
            "req:b",
            "Requirement",
            "req:a",
            props! {},
        )
        .unwrap();
        let found = neighbours(&b, "req:a", Some(&["CONTRADICTS".to_string()])).unwrap();
        assert_eq!(
            lines(&found),
            ["out CONTRADICTS req:d", "in CONTRADICTS req:b"]
        );
    }
}
