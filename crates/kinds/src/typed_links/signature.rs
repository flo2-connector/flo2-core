//! A signature is the caller's own: an author link that names anyone but the caller is refused, and so is the
//! removal of one (detailed design 6, section 2, the unit "typed links and their review"; interface 4, section 7).
//! Where nothing establishes who is calling on a design served for others, no write may sign or settle intent.
//! Each is a registered rule, so every write reaches it: a tool, `create_edge`, the writer's credit, and an import
//! (choice X2). A handler that writes several things asks [`may_sign`], the same rule, before its first write, so a
//! refusal leaves nothing half written.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/intent.rs` (`Signer`, `may_sign`, `check_signature_write`,
//! `check_signature_removal`, `check_settle_write`, `signed_for_another`, `nobody_signs`) and
//! `crates/reflow2-mcp/src/caller.rs` (who the caller is, and how that is known), in reflow2's words.
//!
//! reflow2 checks only where a server is served for others, and the writer's facts say which case a call is
//! (interface 9, rule 2):
//!
//! - **the caller is established** (`Established::Gateway`): the trusted gateway named them on this call, and every
//!   author link the write records names them (reflow2's `Signer::Caller`);
//! - **nothing establishes the caller** (`Established::NotEstablished`, since build 7 of 8, step 4): hosted with no
//!   gateway named, or a gateway that named nobody on this call. Reads and proposals work, and no write may add,
//!   remove or re-date an approver, or move a record into settled intent (reflow2's `Signer::Nobody`);
//! - **on a person's own machine** (`CallerSaid`, `Nobody`) the caller's word is taken and nothing is checked, as
//!   reflow2 installs no signer on a local engine.

use graph::{
    Established, GraphError, Link, LinkPut, Properties, RecordPut, Rule, RunsRules, Scope, Writer,
    WriterFacts,
};
use schema::names;

use crate::common::owners_word::{
    SETTLING, list_of_strings, newly_settles, normalize, role_date_key,
};

/// The rule refusing an author link in someone else's name.
pub const SIGNATURE_RULE: &str = "a signature is the caller's own";

/// The rule refusing the removal of someone else's author link.
pub(crate) const REMOVAL_RULE: &str = "a signature is withdrawn only by its signer";

/// The rule refusing a settle where nothing establishes who is calling.
pub const SETTLE_RULE: &str = "intent is settled only by a caller the server established";

/// Who a write is held to (reflow2's `Signer`): `None` where nothing is checked.
enum Signer<'a> {
    /// The caller the server established, and how it knows, in a phrase a refusal quotes.
    Caller { me: &'a str, how: String },
    /// Nothing establishes the caller: no write may sign or settle, and why.
    Nobody { why: &'a str },
}

/// The signer a write is held to, from the writer's facts (reflow2's `CallerRule::signer`).
fn signer(facts: &WriterFacts) -> Option<Signer<'_>> {
    match (&facts.established, facts.writes_for.as_deref()) {
        (Established::Gateway { name, .. }, Some(me)) => Some(Signer::Caller {
            me,
            how: format!(
                "the trusted gateway `{name}` named them on this call in _meta[\"reflow2/writes_for\"]"
            ),
        }),
        (Established::NotEstablished(why), _) => Some(Signer::Nobody { why }),
        _ => None,
    }
}

fn normalized(mut properties: Properties) -> Properties {
    normalize(&mut properties);
    properties
}

/// reflow2's refusal of a signature in someone else's name (`signed_for_another`): for an author link on `on`, or,
/// asked before a write, for one naming `named` alone.
fn signed_for_another(
    me: &str,
    how: &str,
    named: &str,
    roles: &[String],
    on: Option<&str>,
) -> String {
    let what = match on {
        Some(from) => format!("an AUTHORED_BY on '{from}' naming {named}"),
        None => format!("an AUTHORED_BY naming {named}"),
    };
    let roles = if roles.is_empty() {
        String::new()
    } else {
        format!(" ({})", roles.join(", "))
    };
    format!(
        "Validation error on AUTHORED_BY.contributor: REFUSED, and nothing was written: this call is {me}'s ({how}), \
         and it would record {what}{roles} — a signature in someone else's name. On a server that establishes who \
         is calling, every AUTHORED_BY a call writes, author or approver, is the caller's own. To sign this \
         yourself, name {me}. For {named}'s signature, {named} makes the call through their own sign-in; nobody \
         signs for them here."
    )
}

/// reflow2's refusal where nothing establishes who is calling (`nobody_signs`).
fn nobody_signs(why: &str, what: &str) -> String {
    format!(
        "Validation error on AUTHORED_BY.approver: REFUSED, and nothing was written: this call would {what}, and \
         {why}"
    )
}

/// May this write record `contributor` in `role` on an author link (reflow2's `may_sign`)? The rule the batch
/// applies where the link is put, for a handler to ask before its first write, so a refusal leaves nothing half
/// written. `Err(words)` refuses, in reflow2's words; always `Ok(())` on a person's own machine.
pub(crate) fn may_sign(batch: &dyn Writer, contributor: &str, role: &str) -> Result<(), String> {
    match signer(batch.writer_facts()) {
        None => Ok(()),
        Some(Signer::Caller { me, how }) if contributor != me => Err(signed_for_another(
            me,
            &how,
            contributor,
            &[role.to_string()],
            None,
        )),
        Some(Signer::Caller { .. }) => Ok(()),
        Some(Signer::Nobody { why }) if role == "approver" => Err(nobody_signs(
            why,
            &format!("record {contributor} as the approver"),
        )),
        Some(Signer::Nobody { .. }) => Ok(()),
    }
}

/// Whether an author link's properties carry an approval, and when (reflow2's reading in `check_signature_write`).
fn approval(properties: Option<&Properties>) -> (bool, Option<graph::Value>) {
    properties.map_or((false, None), |p| {
        (
            list_of_strings(p.get("roles"))
                .iter()
                .any(|r| r == "approver"),
            p.get(role_date_key("approver")).cloned(),
        )
    })
}

/// Before an author link is put (reflow2's `check_signature_write`): with a caller established, the link must name
/// the caller, or be rewritten exactly as it is stored; with nothing establishing the caller, the approval it
/// carries, and its date, must stay as they are.
pub(crate) fn check_write(batch: &dyn Writer, put: &LinkPut<'_>) -> Result<(), GraphError> {
    let Some(signer) = signer(put.facts) else {
        return Ok(());
    };
    let (from, to) = (put.link.from.as_str(), put.link.to.as_str());
    let after = normalized(put.link.properties.clone());
    let before = batch
        .link(names::link::AUTHORED_BY, from, to)?
        .map(|l| normalized(l.properties));
    match signer {
        Signer::Caller { me, how } => {
            if to == me || before.as_ref() == Some(&after) {
                return Ok(());
            }
            Err(GraphError::refused(signed_for_another(
                me,
                &how,
                to,
                &list_of_strings(after.get("roles")),
                Some(from),
            )))
        }
        Signer::Nobody { why } => {
            if approval(before.as_ref()) == approval(Some(&after)) {
                return Ok(());
            }
            Err(GraphError::refused(nobody_signs(
                why,
                &format!("change the approval {to} carries on '{from}'"),
            )))
        }
    }
}

/// Before an author link is deleted (reflow2's `check_signature_removal`): with a caller established, only the
/// caller's own may go; with nothing establishing the caller, no approval may.
pub(crate) fn check_removal(
    _: &dyn Writer,
    link: &Link,
    facts: &WriterFacts,
) -> Result<(), GraphError> {
    let Some(signer) = signer(facts) else {
        return Ok(());
    };
    let (from, to) = (link.from.as_str(), link.to.as_str());
    let roles = list_of_strings(normalized(link.properties.clone()).get("roles"));
    match signer {
        Signer::Caller { me, how } if to != me => Err(GraphError::refused(format!(
            "Validation error on AUTHORED_BY.to_id: REFUSED, and nothing was written: this call is {me}'s ({how}), \
             and it would REMOVE {to}'s AUTHORED_BY on '{from}' ({}). On a server that establishes who is calling, \
             a signature is the signer's own to write and to withdraw: {to} withdraws it through their own sign-in. \
             Your own AUTHORED_BY ({me}) is yours to remove.",
            roles.join(", ")
        ))),
        Signer::Nobody { why } if roles.iter().any(|r| r == "approver") => {
            Err(GraphError::refused(nobody_signs(
                why,
                &format!("remove {to}'s approval of '{from}'"),
            )))
        }
        _ => Ok(()),
    }
}

/// Before a record is put (reflow2's `check_settle_write`): with nothing establishing the caller, no value may move
/// into settled intent. With a caller established, the settle stands on its signature, checked where that is
/// written.
fn check_settle(_: &dyn Writer, put: &RecordPut<'_>) -> Result<(), GraphError> {
    let Some(Signer::Nobody { why }) = signer(put.facts) else {
        return Ok(());
    };
    let record = put.record;
    match newly_settles(
        &record.record_type,
        &record.id,
        put.before.map(|b| &b.properties),
        &record.properties,
    ) {
        None => Ok(()),
        Some(settle) => Err(GraphError::refused(nobody_signs(
            why,
            &format!("settle intent ({settle})"),
        ))),
    }
}

/// Register the settle rule for each record type whose stored value settles intent, on an import too, as reflow2
/// asks it at every record write.
pub(crate) fn register_the_settle_rule(design: &dyn RunsRules) -> Result<(), GraphError> {
    for settling in SETTLING {
        design.register_rule(
            Rule::before_record_put(
                format!("{SETTLE_RULE} ({})", settling.record_type),
                Scope::of(settling.record_type),
                check_settle,
            )
            .on_import_too(),
        )?;
    }
    Ok(())
}
