//! A signature is the caller's own: an author link that names anyone but the caller is refused, and so is the
//! removal of one (detailed design 6, section 2, the unit "typed links and their review"; interface 4, section 7).
//! Both are registered rules, so every write reaches them: a tool, `create_edge`, the writer's credit, and an import
//! (choice X2).
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/intent.rs` (`Signer`, `check_signature_write`,
//! `check_signature_removal`, `signed_for_another`) and `crates/reflow2-mcp/src/caller.rs` (who the caller is, and
//! how that is known), in reflow2's words.
//!
//! reflow2 checks only where a server establishes who is calling. Here that is a call whose writer the trusted
//! gateway named (`Established::Gateway`). On a person's own machine the caller's word is taken and nothing is
//! checked, as reflow2 installs no signer on a local engine. reflow2's third case, a server served for others that
//! names nobody on a call (it may then sign and settle nothing), needs the way of running, which a rule is not
//! handed (interface 4, rule 9); it comes with hosting, in build 7 of 8. reflow2's words name the gateway
//! (`the trusted gateway \`flo2.io\``); flo2-core's writer facts do not carry its name, so the words leave it out.

use graph::{Batch, Established, GraphError, Link, LinkPut, Properties, Reader as _, WriterFacts};
use schema::names;

use crate::common::owners_word::{list_of_strings, normalize};

/// The author link's type.
pub const AUTHORED_BY: &str = names::link::AUTHORED_BY;

/// The rule refusing an author link in someone else's name.
pub const SIGNATURE_RULE: &str = "a signature is the caller's own";

/// The rule refusing the removal of someone else's author link.
pub(crate) const REMOVAL_RULE: &str = "a signature is withdrawn only by its signer";

/// How the caller was established, in reflow2's words for a trusted gateway.
const BY_THE_GATEWAY: &str =
    "the trusted gateway named them on this call in _meta[\"reflow2/writes_for\"]";

/// The caller whose signature alone a write may carry, when the call's writer was established (reflow2's
/// `Signer::Caller`); `None` where nothing is checked.
fn caller(facts: &WriterFacts) -> Option<&str> {
    match (&facts.established, facts.writes_for.as_deref()) {
        (Established::Gateway, Some(who)) => Some(who),
        _ => None,
    }
}

fn normalized(mut properties: Properties) -> Properties {
    normalize(&mut properties);
    properties
}

/// reflow2's refusal of a signature in someone else's name (`signed_for_another`), for an author link on `from`.
fn signed_for_another(me: &str, named: &str, roles: &[String], from: &str) -> String {
    let roles = if roles.is_empty() {
        String::new()
    } else {
        format!(" ({})", roles.join(", "))
    };
    format!(
        "Validation error on AUTHORED_BY.contributor: REFUSED, and nothing was written: this call is {me}'s \
         ({BY_THE_GATEWAY}), and it would record an AUTHORED_BY on '{from}' naming {named}{roles} — a signature in \
         someone else's name. On a server that establishes who is calling, every AUTHORED_BY a call writes, author \
         or approver, is the caller's own. To sign this yourself, name {me}. For {named}'s signature, {named} makes \
         the call through their own sign-in; nobody signs for them here."
    )
}

/// Before an author link is put (reflow2's `check_signature_write`): with a caller established, the link must name
/// the caller, or be rewritten exactly as it is stored.
pub(crate) fn check_write(batch: &Batch, put: &LinkPut<'_>) -> Result<(), GraphError> {
    let Some(me) = caller(put.facts) else {
        return Ok(());
    };
    let (from, to) = (put.link.from.as_str(), put.link.to.as_str());
    if to == me {
        return Ok(());
    }
    let after = normalized(put.link.properties.clone());
    let before = batch
        .link(AUTHORED_BY, from, to)?
        .map(|l| normalized(l.properties));
    if before.as_ref() == Some(&after) {
        return Ok(());
    }
    Err(GraphError::refused(signed_for_another(
        me,
        to,
        &list_of_strings(after.get("roles")),
        from,
    )))
}

/// Before an author link is deleted (reflow2's `check_signature_removal`): with a caller established, only the
/// caller's own may go.
pub(crate) fn check_removal(_: &Batch, link: &Link, facts: &WriterFacts) -> Result<(), GraphError> {
    let Some(me) = caller(facts) else {
        return Ok(());
    };
    if link.to == me {
        return Ok(());
    }
    let (from, to) = (link.from.as_str(), link.to.as_str());
    let roles = list_of_strings(normalized(link.properties.clone()).get("roles")).join(", ");
    Err(GraphError::refused(format!(
        "Validation error on AUTHORED_BY.to_id: REFUSED, and nothing was written: this call is {me}'s \
         ({BY_THE_GATEWAY}), and it would REMOVE {to}'s AUTHORED_BY on '{from}' ({roles}). On a server that \
         establishes who is calling, a signature is the signer's own to write and to withdraw: {to} withdraws it \
         through their own sign-in. Your own AUTHORED_BY ({me}) is yours to remove."
    )))
}
