//! The session's shape (interface 9): the facts said once for a connection and with every call, each
//! with how it was established. `host` fills a session in; `callpath` decides what each fact allows
//! and hands on only the narrowed parts (interface 9, sections 1 and 4).

/// How the program is running (interface 9, section 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WayOfRunning {
    /// On a person's own machine, directly or through the holder; the caller's word is taken.
    OwnMachine,
    /// Hosted behind a gateway; only the gateway names the caller.
    Hosted,
}

/// What the way of running allows (interface 9, section 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Allows {
    /// A tool may open a file by a path.
    pub open_files: bool,
    /// A tool may reach out to another server.
    pub reach_out: bool,
    /// The design is served for reading only.
    pub read_only: bool,
}

/// The facts said once, for a connection.
#[derive(Debug, Clone)]
pub struct Connection {
    /// How the program is running.
    pub way: WayOfRunning,
    /// What that way allows.
    pub allows: Allows,
    /// The protocol version the client and the server settled, once settled.
    pub protocol_version: Option<String>,
    /// The client's name and version, as the client stated them: a statement, not a proof.
    pub client: Option<(String, String)>,
    /// The running program's version.
    pub program_version: &'static str,
    /// Whether the running program's file was replaced since it started, as `host` found it on this call: `None`
    /// when it could not look (interface 9; detailed design 7, choice C4).
    pub program_stale: Option<bool>,
    /// The call came through the shell's `--call` door, not a session: a refusal of an unknown argument
    /// then says the tool list cannot be stale (reflow2's two transports).
    pub through_shell: bool,
}

/// How a fact about the caller was established (interface 9, rule 2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Established {
    /// The trusted gateway said so.
    Gateway,
    /// The caller said so, on a person's own machine.
    CallerSaid,
    /// Nobody was named, with why.
    Nobody(&'static str),
}

/// A named contributor, and how the name was established.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named {
    /// A contributor's id, or `None` when nobody was named.
    pub id: Option<String>,
    /// How it was established.
    pub established: Established,
}

/// The facts said with every call (interface 9, section 2). The open design is held by `host` and
/// passed beside these facts, not looked into by `host`.
#[derive(Debug, Clone)]
pub struct CallFacts {
    /// Who the call writes for.
    pub writes_for: Named,
    /// The agent making the call for that person, if one was named.
    pub acting_agent: Named,
    /// The host's short handle for the caller, if one was sent: at most 128 printing characters.
    pub seat: Option<String>,
    /// The design's owners as the host names them: information only (interface 9, rule 5).
    pub design_owners: Vec<String>,
}

impl CallFacts {
    /// A call on a person's own machine that names nobody.
    pub fn nobody_named() -> Self {
        let nobody = Named {
            id: None,
            established: Established::Nobody("no writer was named on this call"),
        };
        Self {
            writes_for: nobody.clone(),
            acting_agent: nobody,
            seat: None,
            design_owners: Vec::new(),
        }
    }

    /// The seat as sent, kept only when it is at most 128 printing characters (interface 9).
    pub fn with_seat(mut self, seat: Option<&str>) -> Self {
        self.seat = seat
            .filter(|s| {
                !s.is_empty() && s.chars().count() <= 128 && s.chars().all(|c| !c.is_control())
            })
            .map(str::to_string);
        self
    }
}

/// A connection's counts of reads and writes, where a connection lasts (interface 9, section 7).
#[derive(Debug, Default)]
pub struct Counts {
    reads: std::sync::atomic::AtomicU64,
    writes: std::sync::atomic::AtomicU64,
}

impl Counts {
    /// Count one call, a read or a write.
    pub fn count(&self, wrote: bool) {
        use std::sync::atomic::Ordering::Relaxed;
        if wrote {
            self.writes.fetch_add(1, Relaxed);
        } else {
            self.reads.fetch_add(1, Relaxed);
        }
    }

    /// The reads and writes counted so far.
    pub fn read(&self) -> (u64, u64) {
        use std::sync::atomic::Ordering::Relaxed;
        (self.reads.load(Relaxed), self.writes.load(Relaxed))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_seat_over_128_characters_or_with_a_control_character_is_treated_as_not_sent() {
        let long = "a".repeat(129);
        assert_eq!(CallFacts::nobody_named().with_seat(Some(&long)).seat, None);
        assert_eq!(CallFacts::nobody_named().with_seat(Some("a\nb")).seat, None);
        assert_eq!(
            CallFacts::nobody_named()
                .with_seat(Some("agent-1"))
                .seat
                .as_deref(),
            Some("agent-1")
        );
    }
}
