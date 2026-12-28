//! Where a call on a hub is aimed (interface 8, section 3; detailed design 9, "Where a call is aimed, and the replies
//! put together"). A hub is a design whose call the host sent with a list of members. In reflow2 0.105.0's order: the
//! `member` argument; an id in the arguments that begins with a member's id and a colon (its **mark**); the tools
//! that never leave the hub; a write, which stays on the hub; and a read, which goes to the hub and each member the
//! caller may read.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-mcp/src/service/view.rs` (`aim`, `take_member`, `members_named`,
//! `member_of`, `strip_member_noting`, `member_without_a_view`, and the words of `serve` where no hub is served), in
//! its words. It says where; `callpath` runs the tool there. `hub` may not name a tool's entry, so what of it
//! matters here comes as [`Asked`].

use std::collections::BTreeSet;

use serde_json::{Map, Value};

use crate::finder::Members;
use crate::pins::Pins;

/// The argument that aims a call at one design of a hub: the id of a member, or of the hub itself.
pub const MEMBER: &str = "member";

/// The refusal of a call that names two designs, before anything runs.
const TWO_DESIGNS: &str = "a write lands in one design; a relation across designs is a typed link record made in one \
     of them — use review_relations with other_design and other_id";

/// Where a call on a hub runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Aim {
    /// On the hub's own design alone, with the note its reply carries when there is something to say of it.
    Hub(Option<String>),
    /// On this one member. It may be one the caller may not read, or one that is not here: the finder says so.
    Member(String),
    /// On the hub, then on each member the caller may read, in turn.
    Every,
}

/// The tool a call asks for, as far as where it is aimed depends on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Asked<'a> {
    /// Its name.
    pub tool: &'a str,
    /// It writes.
    pub writes: bool,
    /// It never leaves the hub's own design unless a member is named (interface 8, rule 8).
    pub stays: bool,
}

/// What a call's arguments named, the marks taken off them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Named {
    /// The members named by a mark, each once, in the order the arguments first name them.
    pub members: Vec<String>,
    /// The ids that carried a mark, as they are without it: each is the member's, whether or not it holds a record
    /// by it, so a reply that gives one back gives it marked, as it came.
    pub ids: BTreeSet<String>,
}

/// Take `member` as a call sent it: `None` when it was not sent, or sent as null; the id, trimmed, when it is text
/// that is not blank; and refused otherwise.
pub fn member_sent(sent: Option<Value>) -> Result<Option<String>, String> {
    match sent {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(id)) if !id.trim().is_empty() => Ok(Some(id.trim().to_string())),
        Some(other) => Err(format!(
            "REFUSED, and nothing ran: `{MEMBER}` must be the graph_id of one design of this hub's view, as a \
             string; got {other}."
        )),
    }
}

/// The argument in which a write says what it read: an object whose names are records' ids (interface 10, section 11).
pub const AS_READ: &str = "as_read";

/// Take the marks off a call's arguments, in one walk over them: every text, at any depth, that begins with the id of
/// one of the hub's members and a colon. An argument's own name is never looked at, and neither is a name inside one, but
/// for [`AS_READ`]'s, whose names are records' ids. A call that names two members is
/// refused by [`aim`], so it does not matter that the marks of both are off.
pub fn take_marks_off(arguments: &mut Map<String, Value>, members: &Members) -> Named {
    fn taken_off(text: &str, members: &[String], named: &mut Named) -> Option<String> {
        let (member, id) = members.iter().find_map(|member| {
            let id = text.strip_prefix(member.as_str())?.strip_prefix(':')?;
            Some((member, id.to_string()))
        })?;
        if !named.members.contains(member) {
            named.members.push(member.clone());
        }
        named.ids.insert(id.clone());
        Some(id)
    }
    fn walk(value: &mut Value, members: &[String], named: &mut Named) {
        match value {
            Value::String(text) => {
                if let Some(id) = taken_off(text, members, named) {
                    *text = id;
                }
            }
            Value::Array(items) => items.iter_mut().for_each(|v| walk(v, members, named)),
            Value::Object(map) => map.values_mut().for_each(|v| walk(v, members, named)),
            _ => {}
        }
    }
    let mut named = Named::default();
    if let Some(Value::Object(read)) = arguments.get_mut(AS_READ) {
        *read = std::mem::take(read)
            .into_iter()
            .map(|(key, mark)| {
                let id = taken_off(&key, &members.named, &mut named);
                (id.unwrap_or(key), mark)
            })
            .collect();
    }
    for value in arguments.values_mut() {
        walk(value, &members.named, &mut named);
    }
    named
}

/// Where a call on a hub is aimed, decided before anything runs: by the `member` it sent, the members its arguments
/// name, and the tool, in that order. Refused, in reflow2's words, when two designs are named, or one that is no
/// design of the hub.
pub fn aim(
    asked: &Asked<'_>,
    member: Option<&str>,
    named: &Named,
    members: &Members,
) -> Result<Aim, String> {
    let two = |designs: &[String]| {
        format!(
            "REFUSED, and nothing ran: this call names {} designs of this hub's view ({}): {TWO_DESIGNS}.",
            designs.len(),
            designs.join(", ")
        )
    };
    let hub = &members.hub;
    let tool = asked.tool;
    if let Some(member) = member {
        let mut designs = vec![member.to_string()];
        designs.extend(named.members.iter().filter(|n| *n != member).cloned());
        if designs.len() > 1 {
            return Err(two(&designs));
        }
        if member == hub {
            return Ok(Aim::Hub(Some(format!(
                "`{MEMBER}` named the hub's own design ({hub}), so `{tool}` ran there alone."
            ))));
        }
        if members.named.iter().any(|m| m == member) {
            return Ok(Aim::Member(member.to_string()));
        }
        return Err(format!(
            "REFUSED, and nothing ran: `{MEMBER}` names design {member}, which is not a design of this hub's view — \
             the hub ({hub}) or one of the members the host named on this call ({}).",
            if members.named.is_empty() {
                "none".to_string()
            } else {
                members.named.join(", ")
            }
        ));
    }
    match named.members.as_slice() {
        [] => {}
        [one] => return Ok(Aim::Member(one.clone())),
        several => return Err(two(several)),
    }
    if asked.stays {
        return Ok(Aim::Hub(Some(format!(
            "`{tool}` is not served as a view: it acted on the hub's own design ({hub}) only. To run it on a member, \
             pass `{MEMBER}` with that member's graph_id, or name the member's ids with their '<graph_id>:' prefix."
        ))));
    }
    if asked.writes {
        return Ok(Aim::Hub(None));
    }
    Ok(Aim::Every)
}

/// Where a call runs on a person's own machine, on a design that pins others.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AimAtPins {
    /// On the design the call came to, with the note its reply carries when `member` named it.
    Here(Option<String>),
    /// On this pinned design, read from its export.
    Pinned(String),
}

/// Where a call that names a pinned design, by `member` or by a mark on its arguments, is aimed (reflow2's
/// `tracked::serve`): on that design's export alone. Refused, in reflow2's words, when two designs are named, when the
/// one named is not pinned, and when the call writes, for an export is another design's record and is never written.
/// `pins` holds one design at least: where a design pins none, there is nothing to aim at ([`no_hub`]).
pub fn aim_at_pins(
    asked: &Asked<'_>,
    member: Option<&str>,
    named: &Named,
    pins: &Pins,
) -> Result<AimAtPins, String> {
    let tool = asked.tool;
    let mut designs: Vec<&str> = member.into_iter().collect();
    designs.extend(
        named
            .members
            .iter()
            .map(String::as_str)
            .filter(|n| Some(*n) != member),
    );
    let one = match designs.as_slice() {
        [] => return Ok(AimAtPins::Here(None)),
        [one] => *one,
        several => {
            return Err(format!(
                "REFUSED, and nothing ran: this call names {} designs ({}). A read runs on one design at a time: name \
                 one, or search them together with search_design and `tracked_designs: true`.",
                several.len(),
                several.join(", ")
            ));
        }
    };
    let here = &pins.here;
    if one == here {
        return Ok(AimAtPins::Here(Some(format!(
            "`{MEMBER}` named this design's own graph_id ({here}), so `{tool}` ran here alone."
        ))));
    }
    if pins.named(one).is_none() {
        return Err(format!(
            "REFUSED, and nothing ran: `{MEMBER}` names design {one}, which this design ({here}) does not pin. Outside \
             a hub's address, `{MEMBER}` aims a READ at a design this one pins by its committed export: {}.",
            pins.as_members().named.join(", ")
        ));
    }
    if asked.writes {
        return Err(format!(
            "REFUSED, and nothing ran: `{tool}` writes, and design {one} is pinned here by its committed export, which \
             this design reads and never writes. Write it in that design's own store, export it there, then re-declare \
             this pin (external_dependency with the same id) to take the new baseline."
        ));
    }
    Ok(AimAtPins::Pinned(one.to_string()))
}

/// The refusal of a call aimed at a pinned design that could not be read, with reflow2's `state` for that and `why`.
pub fn pinned_not_read(tool: &str, design: &str, state: &str, why: &str) -> String {
    format!("REFUSED, and nothing ran: `{tool}` was aimed at design {design} ({state}): {why}.")
}

/// The refusal of `member` on a call the host sent with no list of members: the argument aims a call at one design of
/// a hub, and there is none.
pub fn no_hub(tool: &str) -> String {
    format!(
        "REFUSED, and nothing ran: `{MEMBER}` aims a call at one design of a hub's view, and is honoured only through \
         a hub's address; this call to `{tool}` was not made through one. Call it without `{MEMBER}`, or through the \
         hub."
    )
}

/// The refusal of `member` on a call that carried a list of members this server does not take, with `why`.
pub fn hub_not_served(member: &str, why: &str) -> String {
    format!(
        "REFUSED, and nothing ran: `{MEMBER}` names design {member}, and this server serves no hub's view: {why}."
    )
}

/// The note on the reply to a call that carried a list of members this server does not take, with `why`: it ran on
/// the one design, `here`.
pub fn alone(here: &str, why: &str) -> String {
    format!(
        "This call named a view (_meta[\"reflow2/view_graph_ids\"]) and this server does not serve one: {why}. This \
         reply is design {here} alone."
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pins::{Pinned, ReadAt};
    use serde_json::json;

    fn members() -> Members {
        Members {
            hub: "H".into(),
            named: ["abc", "abcd", "D"].map(String::from).to_vec(),
            readable: ["abc", "abcd"].map(String::from).to_vec(),
            not_readable: vec!["D".into()],
        }
    }

    const READ: Asked<'static> = Asked {
        tool: "get_node",
        writes: false,
        stays: false,
    };

    fn naming(members: &[&str]) -> Named {
        Named {
            members: members.iter().map(ToString::to_string).collect(),
            ids: BTreeSet::new(),
        }
    }

    /// reflow2's order: `member`, then a marked id, then the tools that stay, then a write, then every design.
    #[test]
    fn a_call_is_aimed_by_member_then_by_a_mark_then_by_the_tool() {
        let hub = members();
        let write = Asked {
            writes: true,
            ..READ
        };
        let stays = Asked {
            stays: true,
            ..READ
        };
        for asked in [READ, write, stays] {
            // `member` first, and a mark next, whatever the tool: one that stays on the hub leaves it for either.
            for (member, named) in [
                (Some("abc"), naming(&[])),
                (Some("abc"), naming(&["abc"])),
                (None, naming(&["abc"])),
            ] {
                assert_eq!(
                    aim(&asked, member, &named, &hub),
                    Ok(Aim::Member("abc".into()))
                );
            }
            // A member the caller may not read is still where the call was aimed: the finder refuses it.
            assert_eq!(
                aim(&asked, Some("D"), &naming(&[]), &hub),
                Ok(Aim::Member("D".into()))
            );
            assert!(matches!(
                aim(&asked, Some("H"), &naming(&[]), &hub),
                Ok(Aim::Hub(Some(_)))
            ));
            for (member, named) in [
                (Some("abc"), naming(&["abcd"])),
                (Some("H"), naming(&["abc"])),
                (None, naming(&["abc", "abcd"])),
            ] {
                let refused = aim(&asked, member, &named, &hub).unwrap_err();
                assert!(refused.contains("this call names 2 designs"), "{refused}");
            }
            assert!(
                aim(&asked, Some("Z"), &naming(&[]), &hub)
                    .unwrap_err()
                    .contains("(abc, abcd, D)")
            );
        }
        assert!(matches!(
            aim(&stays, None, &naming(&[]), &hub),
            Ok(Aim::Hub(Some(_)))
        ));
        assert_eq!(aim(&write, None, &naming(&[]), &hub), Ok(Aim::Hub(None)));
        assert_eq!(aim(&READ, None, &naming(&[]), &hub), Ok(Aim::Every));
    }

    /// A member is named by its whole id and a colon, at any depth of the arguments, and never by an argument's name;
    /// what else the arguments hold is left as it was.
    #[test]
    fn a_mark_is_a_members_whole_id_and_a_colon_and_is_taken_off_wherever_it_is() {
        let mut args = json!({
            "from_id": "abc:req:x",
            "nested": {"to": ["abcd:req:y", "abc:req:z"], "abc:key": 1},
            "statement": "plain, of abc:req:x",
            "bare": "abc",
            "longer": "abcde:req:x",
            "inside": "req:abc:x",
            "as_read": {"abc:req:r": "0123456789ab", "req:s": "ba9876543210"},
            "number": 3
        });
        let named = take_marks_off(args.as_object_mut().unwrap(), &members());
        assert_eq!(named.members, ["abc", "abcd"]);
        assert_eq!(
            named.ids,
            ["req:r", "req:x", "req:y", "req:z"]
                .map(String::from)
                .into()
        );
        assert_eq!(
            args,
            json!({
                "from_id": "req:x",
                "nested": {"to": ["req:y", "req:z"], "abc:key": 1},
                "statement": "plain, of abc:req:x",
                "bare": "abc",
                "longer": "abcde:req:x",
                "inside": "req:abc:x",
                "as_read": {"req:r": "0123456789ab", "req:s": "ba9876543210"},
                "number": 3
            })
        );
    }

    #[test]
    fn member_is_an_id_as_text_or_is_refused() {
        assert_eq!(member_sent(Some(json!(" A "))), Ok(Some("A".into())));
        assert_eq!(member_sent(Some(Value::Null)), Ok(None));
        assert_eq!(member_sent(None), Ok(None));
        for bad in [json!(""), json!("  "), json!(3), json!(["A"])] {
            assert!(member_sent(Some(bad)).is_err());
        }
    }

    /// On a person's own machine: `member`, then a mark, each naming one pinned design; a write aimed at one is
    /// refused, and so are two designs, and one that is not pinned.
    #[test]
    fn a_call_is_aimed_at_a_pinned_design_by_member_or_by_a_mark_and_never_to_write() {
        let pins = Pins {
            here: "H".into(),
            pinned: ["abc", "abcd"]
                .map(|id| Pinned {
                    design: id.into(),
                    read_at: ReadAt::default(),
                    ..Pinned::default()
                })
                .to_vec(),
        };
        let at = |member: Option<&str>, marks: &[&str]| {
            aim_at_pins(&READ, member, &naming(marks), &pins)
        };
        assert_eq!(at(None, &[]), Ok(AimAtPins::Here(None)));
        for aimed in [
            at(Some("abc"), &[]),
            at(Some("abc"), &["abc"]),
            at(None, &["abc"]),
        ] {
            assert_eq!(aimed, Ok(AimAtPins::Pinned("abc".into())));
        }
        assert!(matches!(at(Some("H"), &[]), Ok(AimAtPins::Here(Some(_)))));
        for refused in [
            at(Some("H"), &["abc"]),
            at(Some("abc"), &["abcd"]),
            at(None, &["abc", "abcd"]),
        ] {
            assert!(refused.unwrap_err().contains("this call names 2 designs"));
        }
        assert!(at(Some("Z"), &[]).unwrap_err().contains("does not pin"));
        let write = Asked {
            writes: true,
            ..READ
        };
        let refused = aim_at_pins(&write, Some("abc"), &naming(&[]), &pins).unwrap_err();
        assert!(refused.contains("reads and never writes"), "{refused}");
        assert!(matches!(
            aim_at_pins(&write, Some("H"), &naming(&[]), &pins),
            Ok(AimAtPins::Here(Some(_)))
        ));
    }
}
