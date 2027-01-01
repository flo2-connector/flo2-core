//! The owner's word (detailed design 6, section 2, `common/owners_word.rs`): the table of which stored values
//! settle intent, which `kinds`' rule on intent settled with nobody established reads and which `tools` hands to
//! `exchange` for each import, so the two never disagree (owner's word of 2026-12-08: one copy, here); a tool's
//! gate on a settle that carries nobody's name; an approver who must exist; and the signature, an author link
//! with its roles.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/intent.rs` (`SettleWhen`, `SETTLING`, `settling_property`,
//! `settles_intent`), `crates/reflow2-mcp/src/settles.rs` (`gate`, `Unsigned`, `NOBODYS_NAME`),
//! `crates/reflow2-mcp/src/tools/capture.rs` (`status_must_be_known`, `approver_has_a_status_to_sign`,
//! `approver_must_exist`, `sign_as_approver`) and `crates/reflow2-core/src/graph.rs` (`authored_by`,
//! `AUTHORED_ROLES`, `role_date_key`, `role_via_key`, `stamp_via`, `roles_value`, `normalize_authored_by_props`,
//! `contributors_named`, `contributor_name_hint`, `require_contributor`), and `crates/reflow2-mcp/src/service.rs`
//! (`call_can_give_the_owners_word`, read by `add_decision`'s and `replace_text`'s hints).
//!
//! A signature in someone else's name is refused, and the acting agent recorded beside the person it acted for
//! (`ACTS_FOR`), by the typed-links unit's registered rules (`crate::typed_links::signature`, `acting`), which run
//! at the link's put whatever writes it; the signature here names the agent in its `_via` list, as reflow2's does.
//! A settle, or an approval, with nothing establishing the caller on a design served for others is refused by the
//! same unit's registered rules (`crate::typed_links::signature`, since build 7 of 8, step 4), and
//! [`approver_must_exist`] asks that rule before a handler's first write, as reflow2's does.

use graph::{Established, GraphError, Properties, Reader, Value, Writer, WriterFacts};
use schema::names;

/// Whether this call can give the design owner's word (reflow2's `call_can_give_the_owners_word`): with no writer
/// named, on a person's own machine, it can, and hosted it cannot, since nothing there establishes who is calling;
/// a writer named can when the design names no owner, or names them. Behind the trusted gateway, the owners it
/// named on the call are the design's owners when it named any; otherwise the design's own `OWNED_BY` is read.
/// Advisory: nothing is refused on it; `add_decision`'s and `replace_text`'s hints are worded by it.
pub fn owner_can_settle(batch: &dyn Writer) -> Result<bool, GraphError> {
    let facts = batch.writer_facts();
    let Some(who) = facts
        .writes_for
        .as_deref()
        .map(str::trim)
        .filter(|w| !w.is_empty())
    else {
        return Ok(!matches!(facts.established, Established::NotEstablished(_)));
    };
    let owners = match &facts.established {
        Established::Gateway { owners, .. } if !owners.is_empty() => owners.clone(),
        _ => {
            let mut owners = Vec::new();
            for project in batch.records_of_type(names::record::PROJECT)? {
                for link in batch.links_out(&project?.id, Some(names::link::OWNED_BY))? {
                    owners.push(link?.to);
                }
            }
            owners
        }
    };
    Ok(owners.is_empty()
        || owners
            .iter()
            .any(|o| o == who || who.ends_with(&format!(":{o}"))))
}

/// When a stored value settles intent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettleWhen {
    /// Any stated value but these, the values a record lands at.
    NotIn(&'static [&'static str]),
    /// One of these.
    In(&'static [&'static str]),
    /// Any stated value: either value of a rule's `enforced` is the owner's choice about consequence.
    Present,
}

impl SettleWhen {
    /// Whether this stored value settles. Absent and null are the same.
    pub fn settles(&self, value: Option<&Value>) -> bool {
        let value = value.filter(|v| !v.is_null());
        match self {
            SettleWhen::Present => value.is_some(),
            SettleWhen::NotIn(landing) => value.is_some_and(|v| match v.as_str() {
                Some(s) => !landing.contains(&s),
                None => true,
            }),
            SettleWhen::In(set) => value
                .and_then(Value::as_str)
                .is_some_and(|s| set.contains(&s)),
        }
    }
}

/// The one property of a record type whose value settles intent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settling {
    pub record_type: &'static str,
    pub property: &'static str,
    pub when: SettleWhen,
}

/// The table, reflow2's. A decision deferred or contested is settled as one accepted is; superseded and rejected
/// retire rather than decide. An increment closed without arriving is closed on the owner's word; arriving and
/// planning settle nothing.
pub const SETTLING: &[Settling] = &[
    Settling {
        record_type: names::record::REQUIREMENT,
        property: "status",
        when: SettleWhen::NotIn(&["proposed"]),
    },
    Settling {
        record_type: names::record::DECISION,
        property: "status",
        when: SettleWhen::In(&["accepted", "deferred", "contested"]),
    },
    Settling {
        record_type: names::record::DESIGN_RULE,
        property: "enforced",
        when: SettleWhen::Present,
    },
    Settling {
        record_type: names::record::DESIGN_EPOCH,
        property: "status",
        when: SettleWhen::In(&["deferred", "dropped", "superseded"]),
    },
];

/// The settling property of `record_type`, if records of that type state intent.
pub fn settling_property(record_type: &str) -> Option<&'static Settling> {
    SETTLING.iter().find(|s| s.record_type == record_type)
}

/// Whether a record of this type holding these properties states settled intent.
pub fn settles_intent(record_type: &str, properties: &Properties) -> bool {
    settling_property(record_type).is_some_and(|s| s.when.settles(properties.get(s.property)))
}

/// Whether writing `after` over `stored` settles intent anew, as `Decision dec:x status=accepted` (reflow2's
/// `newly_settles` and `NewSettle::describe`): `after` holds a settling value and `stored` did not hold that one.
/// Writing again the value a record already holds is not a new settle; `stored` is `None` for a new record.
pub fn newly_settles(
    record_type: &str,
    id: &str,
    stored: Option<&Properties>,
    after: &Properties,
) -> Option<String> {
    let settling = settling_property(record_type)?;
    let new = after.get(settling.property).filter(|v| !v.is_null());
    if !settling.when.settles(new) {
        return None;
    }
    let old = stored
        .and_then(|s| s.get(settling.property))
        .filter(|v| !v.is_null());
    if old == new {
        return None;
    }
    let shown = match new {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(other) => format!("{other:?}"),
        None => "Null".to_string(),
    };
    Some(format!("{record_type} {id} {}={shown}", settling.property))
}

/// What a tool does with a settle that carries nobody's name (reflow2's `settles::Unsigned`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unsigned {
    /// It refuses the call.
    Refused,
    /// It writes, and the reply says so.
    RecordedWithNote,
}

/// The key a tool's settle declaration is served under on the tool list (reflow2's `settles::META_KEY`).
pub(crate) const SETTLES_META_KEY: &str = "reflow2/settles";

/// The note on a status settled with nobody's name (reflow2's `NOBODYS_NAME`), the reply's `carries_nobodys_name`.
pub const NOBODYS_NAME: &str = "This status is settled intent and carries NOBODY'S NAME: no `approver` was passed, \
     so no AUTHORED_BY role=approver edge was drawn. Where rule:design-intent-moves-only-on-the-owners-word is \
     enforced that is a red build. Re-issue with `approver` (the Contributor whose word this is), or draw \
     authored_by(role='approver') yourself.";

/// A tool's gate on a settle (reflow2's `settles::gate`): nothing to say when the call settles nothing or names an
/// approver; otherwise refused in reflow2's words, or let through with [`NOBODYS_NAME`], as the tool declares.
/// `what` is what the call would record, as in "a Requirement past `proposed`".
pub fn gate(
    tool: &str,
    settles: bool,
    approver: Option<&str>,
    what: &str,
    unsigned: Unsigned,
) -> Result<Option<&'static str>, String> {
    if !settles || approver.is_some() {
        return Ok(None);
    }
    match unsigned {
        Unsigned::Refused => Err(format!(
            "`{tool}` will not record {what} with nobody's name on it: pass `approver` — the Contributor whose \
             word this is — in the same call, and the signature is drawn as AUTHORED_BY role=approver. Or omit \
             the status and let it land at the default; an agent may draft and recommend without limit, but \
             moving intent past its landing status is the owner's act \
             (rule:design-intent-moves-only-on-the-owners-word). Which arguments settle this tool is declared \
             on it, under _meta[\"{SETTLES_META_KEY}\"]. Nothing was written."
        )),
        Unsigned::RecordedWithNote => Ok(Some(NOBODYS_NAME)),
    }
}

/// A status the record type does not declare is refused in reflow2's words (`status_must_be_known`). The
/// arguments' check against the tool's description refuses it first, so this is reached only by a caller that
/// skips that check.
pub(crate) fn status_must_be_known(
    tool: &str,
    record_type: &str,
    status: Option<&str>,
) -> Result<(), String> {
    let legal = schema::the_schema()
        .record_type(record_type)
        .and_then(|d| d.properties.get("status"))
        .and_then(|p| p.values.clone());
    if let (Some(st), Some(legal)) = (status, legal)
        && !legal.iter().any(|l| l == st)
    {
        return Err(format!(
            "`{tool}`: `{st}` is not a {record_type} status — one of {}. Nothing was written.",
            legal.join(", ")
        ));
    }
    Ok(())
}

/// When an approver is named and the call stores no status past `landing`, the approver is not drawn and the
/// reply's `approver_not_drawn` says why (reflow2's `approver_has_a_status_to_sign`).
pub(crate) fn approver_has_a_status_to_sign(
    status: Option<&str>,
    approver: Option<&str>,
    landing: &str,
) -> Option<String> {
    approver?;
    let sets = match status {
        None => "sets no `status`".to_string(),
        Some(s) if s == landing => {
            format!("sets `status: {landing}`, where a node lands with nobody's word")
        }
        Some(_) => return None,
    };
    Some(format!(
        "`approver` was NOT drawn: it is the owner's signature on the status a call stores past `{landing}`, and \
         this call {sets}, so there was nothing for it to sign. Pass the `status` the owner chose with it to \
         record their word."
    ))
}

/// The contributors whose display name is `text` (reflow2's `contributors_named`), read by `name`, an indexed
/// property (detailed design 6, section 6), where reflow2 read every contributor. reflow2 compared names trimmed
/// and without regard to case; a read by key finds the name as given, trimmed.
fn contributors_named<R: Reader + ?Sized>(
    reader: &R,
    text: &str,
) -> Result<Vec<String>, GraphError> {
    let want = text.trim();
    if want.is_empty() {
        return Ok(Vec::new());
    }
    let mut ids = Vec::new();
    for c in reader.records_by_property(
        names::record::CONTRIBUTOR,
        "name",
        &Value::String(want.to_string()),
    )? {
        ids.push(c?.id);
    }
    ids.sort();
    Ok(ids)
}

/// reflow2's hint when a display name is given where a contributor's id belongs (`contributor_name_hint`).
pub(crate) fn contributor_name_hint<R: Reader + ?Sized>(
    reader: &R,
    text: &str,
) -> Result<Option<String>, GraphError> {
    let ids = contributors_named(reader, text)?;
    let why = "A Contributor is named by its id, never by its display name, so that the record names one person \
               for certain.";
    Ok(match ids.as_slice() {
        [] => None,
        [one] => Some(format!(
            "`{text}` is the display name of Contributor `{one}`: pass its id, `{one}`. {why}"
        )),
        many => Some(format!(
            "`{text}` is the display name of {} Contributors ({}): pass the id of the one you mean. {why}",
            many.len(),
            many.iter()
                .map(|id| format!("`{id}`"))
                .collect::<Vec<_>>()
                .join(", ")
        )),
    })
}

/// A contributor must exist under `id` for `tool` to name them (reflow2's `require_contributor`); the refusal is
/// reflow2's, as its validation error reads: an actor by that id is the wrong kind; a display name gets the hint.
/// reflow2 points to `add_contributor`, which flo2-core does not keep, so the words say to record the Contributor
/// without naming a tool (interface 10, rule 7; the owner's word of 2026-12-09).
pub fn require_contributor<R: Reader + ?Sized>(
    reader: &R,
    id: &str,
    tool: &str,
    verb: &str,
) -> Result<Result<(), String>, GraphError> {
    if reader.record(names::record::CONTRIBUTOR, id)?.is_some() {
        return Ok(Ok(()));
    }
    let message = if reader.record(names::record::ACTOR, id)?.is_some() {
        format!(
            "'{id}' EXISTS BUT IS AN Actor, and `{tool}` needs a Contributor — so this is a wrong TYPE, not a wrong \
             id, and looking for a better id will not find one. The two are different on purpose: an Actor is a \
             role the DESIGNED SYSTEM interacts with, a Contributor is a person who works on the design. To \
             {verb}, record the human as a Contributor first (its id may differ from '{id}'), then call `{tool}` \
             again with that id."
        )
    } else if let Some(hint) = contributor_name_hint(reader, id)? {
        format!("no Contributor has the id '{id}', so there is nobody to {verb}. {hint}")
    } else {
        format!(
            "no Contributor '{id}' exists yet, so there is nobody to {verb}. RECORD the Contributor '{id}' FIRST, \
             then call `{tool}` again. (flo2-core will not invent the person: authorship nobody declared is \
             a name no colleague can ask about.)"
        )
    };
    Ok(Err(format!(
        "Validation error on Contributor.contributor_id: {message}"
    )))
}

/// An approver named must be a contributor of this design (reflow2's `approver_must_exist`), in its words, without
/// the pointer to `add_contributor`, which flo2-core does not keep. One who exists must be one this call may record
/// as the approver: hosted, the caller the gateway named, and nobody where nothing establishes the caller, asked of
/// the rule the batch applies where the signature is written, before anything is (reflow2's `may_sign`; since
/// build 7 of 8, step 4).
pub fn approver_must_exist(
    batch: &dyn Writer,
    approver: Option<&str>,
    tool: &str,
) -> Result<Result<(), String>, GraphError> {
    let Some(who) = approver else {
        return Ok(Ok(()));
    };
    if batch.record(names::record::CONTRIBUTOR, who)?.is_some() {
        return Ok(
            crate::typed_links::signature::may_sign(batch, who, "approver")
                .map_err(|words| format!("`{tool}`: {words}")),
        );
    }
    Ok(Err(match contributor_name_hint(batch, who)? {
        Some(hint) => format!(
            "`{tool}`: no Contributor has the id `{who}` in this design, so nothing was written. {hint}"
        ),
        None => format!(
            "`{tool}`: no Contributor `{who}` in this design, so nothing was written. An approver who does not \
             exist would attach the owner's authority to a name nobody can check. Record them as a Contributor \
             first, or check the id."
        ),
    }))
}

/// The roles an author link may carry, in their order (reflow2's `AUTHORED_ROLES`).
pub(crate) const AUTHORED_ROLES: [&str; 3] = ["author", "reviewer", "approver"];

/// The property holding when a role acted (reflow2's `role_date_key`).
pub(crate) fn role_date_key(role: &str) -> &'static str {
    match role {
        "reviewer" => "reviewed_at",
        "approver" => "approved_at",
        _ => "authored_at",
    }
}

/// The property listing the agents a role acted through (reflow2's `role_via_key`).
pub(crate) fn role_via_key(role: &str) -> &'static str {
    match role {
        "reviewer" => "reviewed_via",
        "approver" => "approved_via",
        _ => "authored_via",
    }
}

/// The roles an author link carries: its `roles` set, or, on a link written before roles were a set, its one `role`,
/// `author` when unsaid (reflow2's `authored_roles`).
pub fn authored_roles(props: &Properties) -> Vec<String> {
    let set = list_of_strings(props.get("roles"));
    if !set.is_empty() {
        return set;
    }
    vec![
        props
            .get("role")
            .and_then(Value::as_str)
            .unwrap_or("author")
            .to_string(),
    ]
}

/// The agents an author link says `role` acted through (reflow2's `role_via`).
pub fn role_via(props: &Properties, role: &str) -> Vec<String> {
    list_of_strings(props.get(role_via_key(role)))
}

pub(crate) fn list_of_strings(v: Option<&Value>) -> Vec<String> {
    match v {
        Some(Value::List(items)) => items
            .iter()
            .filter_map(|x| x.as_str().map(str::to_string))
            .collect(),
        _ => Vec::new(),
    }
}

pub(crate) fn roles_value(mut roles: Vec<String>) -> Value {
    roles.sort_by_key(|r| {
        AUTHORED_ROLES
            .iter()
            .position(|k| k == r)
            .unwrap_or(usize::MAX)
    });
    roles.dedup();
    Value::List(roles.into_iter().map(Value::String).collect())
}

/// An author link written before roles were a set, its `role` and `acted_at` folded into `roles` and the role's
/// date (reflow2's `normalize_authored_by_props`). `exchange` folds the same on import, with its own copy, as it
/// may not use `kinds`.
pub(crate) fn normalize(props: &mut Properties) {
    let legacy_role = props
        .remove("role")
        .and_then(|v| v.as_str().map(str::to_string));
    let legacy_at = props
        .remove("acted_at")
        .and_then(|v| v.as_str().map(str::to_string));
    if matches!(props.get("roles"), Some(Value::List(_))) {
        return;
    }
    let mut roles = list_of_strings(props.get("roles"));
    let role = legacy_role.unwrap_or_else(|| "author".to_string());
    if !roles.contains(&role) {
        roles.push(role.clone());
    }
    if let Some(at) = legacy_at {
        let key = role_date_key(&role);
        if !props.contains_key(key) {
            props.insert(key.to_string(), Value::String(at));
        }
    }
    props.insert("roles".into(), roles_value(roles));
}

/// Draw or add to the author link from the record `from_type`/`from_id` to the contributor `who`, with `role`
/// (reflow2's core `authored_by`): one link per record and contributor, its roles a set; the role's date when
/// `acted_at` is given; the acting agent, when one is named and is not `who`, in the role's `_via` list. A role
/// outside [`AUTHORED_ROLES`] and a contributor who does not exist are refused in reflow2's words.
pub fn authored_by(
    batch: &mut dyn Writer,
    from_type: &str,
    from_id: &str,
    who: &str,
    role: &str,
    acted_at: Option<&str>,
) -> Result<Result<(), String>, GraphError> {
    if !AUTHORED_ROLES.contains(&role) {
        return Ok(Err(format!(
            "Validation error on AUTHORED_BY.role: '{role}' is not an AUTHORED_BY role (one of {})",
            AUTHORED_ROLES.join(", ")
        )));
    }
    if let Err(words) = require_contributor(&*batch, who, "authored_by", "author this")? {
        return Ok(Err(words));
    }
    let mut props = match batch.link(names::link::AUTHORED_BY, from_id, who)? {
        Some(existing) => {
            let mut p = existing.properties;
            normalize(&mut p);
            p
        }
        None => Properties::new(),
    };
    let mut roles = list_of_strings(props.get("roles"));
    if !roles.iter().any(|r| r == role) {
        roles.push(role.to_string());
    }
    props.insert("roles".into(), roles_value(roles));
    if let Some(at) = acted_at {
        props.insert(role_date_key(role).into(), Value::String(at.to_string()));
    }
    let facts: WriterFacts = batch.writer_facts().clone();
    if let Some(agent) = facts.acting_agent.as_deref().filter(|a| *a != who) {
        let key = role_via_key(role);
        let mut via = list_of_strings(props.get(key));
        via.push(agent.to_string());
        via.sort();
        via.dedup();
        props.insert(
            key.into(),
            Value::List(via.into_iter().map(Value::String).collect()),
        );
    }
    batch.put_link(
        names::link::AUTHORED_BY,
        from_type,
        from_id,
        names::record::CONTRIBUTOR,
        who,
        props,
    )?;
    Ok(Ok(()))
}

/// The owner's signature on a record: the author link with the role `approver` (reflow2's `sign_as_approver`). A move of
/// status this call made keeps who signed it and the day given (`crate::status_moves`).
pub fn sign_as_approver(
    batch: &mut dyn Writer,
    record_type: &str,
    id: &str,
    approver: Option<&str>,
    acted_at: Option<&str>,
) -> Result<Result<(), String>, GraphError> {
    match approver {
        Some(who) => {
            let signed = authored_by(batch, record_type, id, who, "approver", acted_at)?;
            if signed.is_ok() {
                crate::status_moves::signed(batch, record_type, id, who, acted_at)?;
            }
            Ok(signed)
        }
        None => Ok(Ok(())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(property: &str, value: Value) -> Properties {
        let mut p = Properties::new();
        p.insert(property.to_string(), value);
        p
    }

    #[test]
    fn each_row_settles_as_reflow2s_does() {
        assert!(!settles_intent(
            "Requirement",
            &with("status", "proposed".into())
        ));
        assert!(settles_intent(
            "Requirement",
            &with("status", "approved".into())
        ));
        assert!(!settles_intent("Requirement", &Properties::new()));
        assert!(settles_intent(
            "Decision",
            &with("status", "contested".into())
        ));
        assert!(!settles_intent(
            "Decision",
            &with("status", "rejected".into())
        ));
        assert!(settles_intent(
            "DesignRule",
            &with("enforced", Value::Bool(false))
        ));
        assert!(!settles_intent(
            "DesignRule",
            &with("enforced", Value::Null)
        ));
        assert!(settles_intent(
            "DesignEpoch",
            &with("status", "dropped".into())
        ));
        assert!(!settles_intent(
            "DesignEpoch",
            &with("status", "arrived".into())
        ));
        assert!(!settles_intent(
            "Capability",
            &with("status", "realized".into())
        ));
    }

    #[test]
    fn only_a_settling_value_the_record_did_not_hold_settles_anew() {
        let accepted = with("status", "accepted".into());
        let proposed = with("status", "proposed".into());
        assert_eq!(
            newly_settles("Decision", "dec:x", None, &accepted).as_deref(),
            Some("Decision dec:x status=accepted")
        );
        assert_eq!(
            newly_settles("Decision", "dec:x", Some(&proposed), &accepted).as_deref(),
            Some("Decision dec:x status=accepted")
        );
        assert_eq!(
            newly_settles("Decision", "dec:x", Some(&accepted), &accepted),
            None
        );
        assert_eq!(
            newly_settles("Decision", "dec:x", Some(&accepted), &proposed),
            None
        );
        assert_eq!(
            newly_settles(
                "DesignRule",
                "rule:a",
                None,
                &with("enforced", Value::Bool(false))
            )
            .as_deref(),
            Some("DesignRule rule:a enforced=false")
        );
        assert_eq!(newly_settles("Actor", "act:a", None, &accepted), None);
    }

    #[test]
    fn every_record_type_of_the_table_is_one_the_schema_declares_with_its_property() {
        let schema = schema::the_schema();
        for s in SETTLING {
            let def = schema
                .record_type(s.record_type)
                .unwrap_or_else(|| panic!("{} is not declared", s.record_type));
            assert!(
                def.properties.contains_key(s.property),
                "{}.{} is not declared",
                s.record_type,
                s.property
            );
        }
    }
}
