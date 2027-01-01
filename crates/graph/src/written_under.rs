//! Which version of the schema a design is written under (detailed design 2, section 3, "The versions of the schema").
//!
//! A design is made under the newest version the program knows, and its store keeps that number. Its owner moves it to a
//! later one with an accepted decision that names the version ([`MOVES_SCHEMA_TO`]), and that decision is the move: nothing
//! already in the design is changed, and taking the word back takes the move back. What a store says it is written under
//! follows this answer, so that a program that does not know the version refuses the design (`kinds`' rule and `exchange`).
//! Every design is read with the newest version, which holds what each before it does; only a write asks this.

use schema::names::record;
use shared_graph::{GraphError, Reader, Record, Schema, Value};

/// The property of an accepted decision that names the version its owner moves the design to. The schema does not declare
/// it, as it does not a decision's `if_undone`: an undeclared property is kept and named.
pub const MOVES_SCHEMA_TO: &str = "moves_schema_to";

/// The version a decision moves its design to, whatever its status, when it names one.
pub fn moves_to(decision: &Record) -> Option<u32> {
    let named = decision.properties.get(MOVES_SCHEMA_TO)?;
    named.as_i64().and_then(|n| u32::try_from(n).ok())
}

/// The version of the schema the design of `reader` is written under: the latest an accepted decision moves it to, and
/// else the one its store was made under (`made_under`, from [`shared_graph::Design::made_under`]; none reads as the newest). `but`
/// leaves one decision out: what the version would be without it.
pub fn written_under(
    reader: &dyn Reader,
    made_under: Option<u32>,
    but: Option<&str>,
) -> Result<u32, GraphError> {
    let newest = reader.schema().versions().iter().map(|f| f.version).max();
    let newest = newest.unwrap_or_default();
    let made_under = made_under.unwrap_or(newest);
    // Nothing is read for a design that cannot be moved further.
    if made_under >= newest {
        return Ok(made_under);
    }
    let mut version = made_under;
    for decision in reader.records_of_type(record::DECISION)? {
        let decision = decision?;
        let accepted =
            decision.properties.get("status").and_then(Value::as_str) == Some("accepted");
        if accepted
            && but != Some(decision.id.as_str())
            && let Some(to) = moves_to(&decision)
        {
            version = version.max(to);
        }
    }
    Ok(version)
}

/// The version that brought a type in, in the schema the design was opened with: that of the file it is first declared in.
fn since(schema: &Schema, type_name: &str) -> Option<u32> {
    let file = schema.declared_in(type_name, None)?;
    let of = schema.versions().iter().find(|f| f.file == file);
    of.map(|f| f.version)
}

/// The record types a design under `version` may not hold and holds, each with how many, in order of name. Something is
/// here only when a write or a file would leave the design with records its version does not have.
pub fn held_beyond(
    reader: &dyn Reader,
    version: u32,
) -> Result<Vec<(&'static str, u64)>, GraphError> {
    let schema = reader.schema();
    let mut found = Vec::new();
    for name in schema.record_types() {
        if since(schema, name).is_some_and(|since| since > version) {
            let held = reader.count_records(Some(name))?;
            if held > 0 {
                found.push((name, held));
            }
        }
    }
    Ok(found)
}
