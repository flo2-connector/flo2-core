//! The reply's sentences for the links a call drew and the ones already there (detailed design 6, section 2,
//! `common/drawn.rs`).
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/drawn_edges.rs` (`DrawnEdges`, `sentence`): every link a
//! constructor draws is named in its reply as a sentence with its subject first. The handler in `tools` puts them
//! in the reply: `edges_drawn` whenever any link was touched, possibly empty, and `edges_already_present` only
//! when one was already there.

use graph::{GraphError, Reader};

/// A link as the reply says it: `{from} {LINK} {to}`.
pub fn sentence(from: &str, link_type: &str, to: &str) -> String {
    format!("{from} {link_type} {to}")
}

/// The links a call drew and the ones it found already there, in the order it met them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Drawn {
    /// Drawn by this call.
    pub drawn: Vec<String>,
    /// Already there.
    pub already_present: Vec<String>,
}

impl Drawn {
    /// A link this call drew.
    pub fn drew(&mut self, from: &str, link_type: &str, to: &str) {
        self.drawn.push(sentence(from, link_type, to));
    }

    /// A link that was already there.
    pub fn found(&mut self, from: &str, link_type: &str, to: &str) {
        self.already_present.push(sentence(from, link_type, to));
    }

    /// Say whether the link is there before it is drawn, and note it as drawn or found (reflow2's `classify`).
    pub fn classify<R: Reader + ?Sized>(
        &mut self,
        reader: &R,
        from: &str,
        link_type: &str,
        to: &str,
    ) -> Result<bool, GraphError> {
        let was = reader.link(link_type, from, to)?.is_some();
        if was {
            self.found(from, link_type, to);
        } else {
            self.drew(from, link_type, to);
        }
        Ok(was)
    }

    /// Whether no link was touched, so the reply says nothing of links.
    pub fn is_empty(&self) -> bool {
        self.drawn.is_empty() && self.already_present.is_empty()
    }

    /// Add another call part's sentences after these.
    pub fn extend(&mut self, other: Drawn) {
        self.drawn.extend(other.drawn);
        self.already_present.extend(other.already_present);
    }
}
