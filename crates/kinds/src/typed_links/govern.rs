//! `governed_by` and `authored_by`: a record shaped by a ruling, and a record's author, reviewer or approver (detailed
//! design 6, section 2, the unit "typed links and their review").
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/tools/capture.rs` (`governed_by_on`, `parks_block`,
//! `authored_by_on`), `crates/reflow2-core/src/graph.rs` (`governed_by`, `draw_edge_keeping`, `authored_by`) and
//! `crates/reflow2-core/src/heal.rs` (`parking_ruling_effect`), in reflow2's words and order. A signature in someone
//! else's name, and the acting agent beside the person, are the unit's registered rules: they run at the link's put,
//! as reflow2's run at its one link write.

use schema::names;
use serde::{Deserialize, Serialize};

use graph::{ById, GraphError, Link, Reader, Writer};

use crate::common::owners_word;
use crate::common::prose::{
    OpenProse, SettledQuestionProse, open_prose, prior_status, settled_question_block,
};
use crate::common::resolve::{Unresolved, resolve};
use crate::{Refused, checked};

/// `governed_by`'s arguments (reflow2's `GovernedByReq`, whose name a refusal of arguments that are not an object
/// gives).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(expecting = "struct GovernedByReq", deny_unknown_fields)]
pub struct GovernedBy {
    #[serde(default, alias = "node_type")]
    pub from_type: Option<String>,
    #[serde(alias = "node_id")]
    pub from_id: String,
    #[serde(default)]
    pub to_type: Option<String>,
    pub to_id: String,
    #[serde(default)]
    pub ruling: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

/// What a `parks` ruling does, said on the write that stores it (reflow2's `parks_block`), in its three shapes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Parks {
    /// The ruling is an accepted decision.
    InForce {
        in_force: bool,
        ruling_status: &'static str,
    },
    /// The ruling is a decision not accepted yet: its status, none when it has none.
    NotYet {
        in_force: bool,
        ruling_status: Option<String>,
        note: String,
    },
    /// Refused before the write; never in a reply.
    Never { in_force: bool },
}

/// The link `governed_by` stored, with what it says beside it.
#[derive(Debug, Clone, PartialEq)]
pub struct Governed {
    pub link: Link,
    pub parks: Option<Parks>,
    pub settled_question_prose: Option<SettledQuestionProse>,
}

/// `authored_by`'s arguments (reflow2's `AuthoredByReq`, whose name a refusal of arguments that are not an object
/// gives).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(expecting = "struct AuthoredByReq", deny_unknown_fields)]
pub struct AuthoredBy {
    #[serde(default, alias = "node_type")]
    pub from_type: Option<String>,
    #[serde(alias = "node_id")]
    pub from_id: String,
    #[serde(alias = "to_id")]
    pub contributor_id: String,
    #[serde(default)]
    pub role: Option<String>,
    #[serde(default)]
    pub acted_at: Option<String>,
}

pub(crate) fn resolved<R: Reader + ?Sized>(
    reader: &R,
    given: Option<&str>,
    id: &str,
    field: &str,
) -> Result<String, Refused> {
    resolve(reader, given, id, field).map_err(|u| match u {
        Unresolved::Refusal(words) => Refused::Refusal(words),
        Unresolved::Failure(words) => Refused::Failure(words),
    })
}

/// Whether a `parks` ruling at `ruling` takes effect (reflow2's `parking_ruling_effect`): in force for an accepted
/// decision, not yet for another, never for anything else, with the type that id holds.
enum Effect {
    InForce,
    NotYet(Option<String>),
    Never(Option<String>),
}

fn effect(batch: &dyn Writer, ruling: &str) -> Result<Effect, GraphError> {
    if batch.record(names::record::DECISION, ruling)?.is_some() {
        return Ok(
            match prior_status(batch, names::record::DECISION, ruling)? {
                Some(s) if s == "accepted" => Effect::InForce,
                status => Effect::NotYet(status),
            },
        );
    }
    Ok(Effect::Never(match batch.record_by_id(ruling)? {
        ById::One(r) => Some(r.record_type),
        ById::Several(types) => types.into_iter().next(),
        ById::Absent => None,
    }))
}

/// Record that a record is shaped by a ruling (reflow2's `governed_by`): the ruling's type is resolved, then the
/// record's; a `parks` ruling that could never park is refused; the link keeps what it held, with the ruling and
/// note laid over it when given. A link to an accepted decision has its record's prose read for a question still
/// open.
pub fn governed_by(batch: &mut dyn Writer, args: GovernedBy) -> Result<Governed, Refused> {
    let to_type = resolved(&*batch, args.to_type.as_deref(), &args.to_id, "to_type")?;
    let from_type = resolved(
        &*batch,
        args.from_type.as_deref(),
        &args.from_id,
        "from_type",
    )?;
    let (from, to) = (args.from_id.as_str(), args.to_id.as_str());
    let parks = match args.ruling.as_deref() {
        Some("parks") => Some(effect(batch, to)?),
        _ => None,
    };
    if let Some(Effect::Never(found)) = &parks {
        let what = found
            .as_deref()
            .map_or_else(|| "no node at all".to_string(), |t| format!("a {t}"));
        return Err(Refused::Refusal(format!(
            "`governed_by` will not record `{from}` parked under `{to}`: that id holds {what}, and only an ACCEPTED \
             Decision parks anything — every reader of a parks ruling asks exactly that, so this edge would be a \
             claim none of them ever honours. Point `ruling: parks` at the Decision that says why the state is \
             deliberate (settle it with set_decision_status and `approver`), or leave `ruling` out to record that \
             this node is simply shaped by `{to}`. Nothing was written."
        )));
    }
    let mut properties = batch
        .link(names::link::GOVERNED_BY, from, to)?
        .map(|l| l.properties)
        .unwrap_or_default();
    for (key, value) in [("ruling", &args.ruling), ("note", &args.note)] {
        if let Some(v) = value {
            properties.insert(key.to_string(), graph::Value::String(v.clone()));
        }
    }
    batch.put_link(
        names::link::GOVERNED_BY,
        &from_type,
        from,
        &to_type,
        to,
        properties,
    )?;
    let link = batch
        .link(names::link::GOVERNED_BY, from, to)?
        .ok_or_else(|| {
            Refused::Failure(format!(
                "the GOVERNED_BY from '{from}' to '{to}' was not stored"
            ))
        })?;
    let settled = to_type == names::record::DECISION
        && prior_status(batch, &to_type, to)?.as_deref() == Some("accepted");
    let hits: Vec<OpenProse> = if settled {
        batch
            .record(&from_type, from)?
            .and_then(|r| open_prose(from, &from_type, &r.properties))
            .into_iter()
            .collect()
    } else {
        Vec::new()
    };
    let parks = parks.map(|e| match e {
        Effect::InForce => Parks::InForce {
            in_force: true,
            ruling_status: "accepted",
        },
        Effect::NotYet(status) => {
            let is = status
                .as_deref()
                .map_or_else(|| "a Decision with no status".to_string(), |s| format!("`{s}`"));
            Parks::NotYet {
                in_force: false,
                note: format!(
                    "Recorded, and it PARKS NOTHING YET: `{to}` is {is}, and only an ACCEPTED Decision parks — a \
                     musing must not suppress a finding. Every finding that reads parking keeps reporting `{from}` \
                     until the ruling is accepted; settling it is the owner's act (set_decision_status with \
                     `approver`)."
                ),
                ruling_status: status,
            }
        }
        Effect::Never(_) => Parks::Never { in_force: false },
    });
    Ok(Governed {
        link,
        parks,
        settled_question_prose: settled_question_block(to, hits),
    })
}

/// Record a record's author, reviewer or approver (reflow2's `authored_by`): the record's type is resolved, then the
/// role (author when none is named) is added to the link's set, with its date when given.
pub fn authored_by(batch: &mut dyn Writer, args: AuthoredBy) -> Result<Link, Refused> {
    let from_type = resolved(
        &*batch,
        args.from_type.as_deref(),
        &args.from_id,
        "from_type",
    )?;
    let role = args.role.as_deref().unwrap_or("author");
    checked(owners_word::authored_by(
        batch,
        &from_type,
        &args.from_id,
        &args.contributor_id,
        role,
        args.acted_at.as_deref(),
    ))?;
    batch
        .link(
            names::link::AUTHORED_BY,
            &args.from_id,
            &args.contributor_id,
        )?
        .ok_or_else(|| {
            Refused::Failure(format!(
                "the AUTHORED_BY from '{}' to '{}' was not stored",
                args.from_id, args.contributor_id
            ))
        })
}
