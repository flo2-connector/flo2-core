//! Helpers shared by the checks of `graph`'s interfaces. Every design is in memory (`store`'s `Place::Memory`).
#![allow(dead_code)]

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use graph::{
    Batch, ChangeList, Design, GraphError, Link, Properties, Record, Stream, WriterFacts, props,
};

/// A new in-memory design, its clock counting up one microsecond a call from a fixed time.
pub fn design() -> Design {
    let design = Design::in_memory("0123456789abcdef", "test-design").expect("a new design");
    let tick = Arc::new(AtomicU64::new(0));
    design.set_clock(Arc::new(move || {
        let n = tick.fetch_add(1, Ordering::Relaxed);
        graph::format_stamp_time(1_796_515_200, n as u32)
    }));
    design
}

/// An ordinary batch, for nobody named.
pub fn batch(design: &Design) -> Batch {
    design
        .batch(Duration::from_secs(5), WriterFacts::nobody("a test"))
        .expect("a batch")
}

/// An ordinary batch for one contributor, said by the caller.
pub fn batch_for(design: &Design, who: &str) -> Batch {
    design
        .batch(
            Duration::from_secs(5),
            WriterFacts {
                writes_for: Some(who.to_string()),
                established: graph::Established::CallerSaid,
                acting_agent: None,
            },
        )
        .expect("a batch")
}

/// A requirement's properties.
pub fn req(name: &str) -> Properties {
    props! {"name" => name, "statement" => format!("{name} holds.")}
}

/// A capability's properties.
pub fn cap(name: &str) -> Properties {
    props! {"name" => name, "description" => format!("{name} is done.")}
}

/// Every item of a stream.
pub fn all<T>(stream: Result<Stream<'_, T>, GraphError>) -> Vec<T> {
    stream
        .expect("a stream")
        .collect::<Result<Vec<T>, GraphError>>()
        .expect("every item")
}

/// The ids of records.
pub fn ids(records: &[Record]) -> Vec<String> {
    records.iter().map(|r| r.id.clone()).collect()
}

/// Links as `TYPE from -> to`.
pub fn shown(links: &[Link]) -> Vec<String> {
    links
        .iter()
        .map(|l| format!("{} {} -> {}", l.link_type, l.from, l.to))
        .collect()
}

/// A list's entries, one line each.
pub fn entries(list: &ChangeList) -> Vec<String> {
    list.entries.iter().map(|e| format!("{e:?}")).collect()
}
