//! Who a record or a link was last written for, and the agent it went through, in the words a reply says it in (interface 10,
//! section 11, "`get_node`: the argument `last_written`"). `graph` keeps both beside each; here they are made into what a
//! reader is told, with "unknown" wherever nobody was named, so a blank is never read as a person who acted alone.

use graph::{GraphError, LastWriter, Reader, StampOrigin};
use serde::Serialize;

use crate::common::who_acted::is_an_agent;

/// What is said where nobody was named.
pub const UNKNOWN: &str = "unknown";

/// Who something was last written for, and through which agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LastWritten {
    /// The person's id, or "unknown".
    #[serde(rename = "for")]
    pub writes_for: String,
    /// The agent's id, or "unknown".
    pub through: String,
    /// Whether this is what an imported file said, and was not seen here.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub brought_in: bool,
}

/// `writer` as a reply says it.
pub fn of<R: Reader + ?Sized>(reader: &R, writer: &LastWriter) -> Result<LastWritten, GraphError> {
    let person = writer.writes_for.as_deref();
    let agent = through(reader, person, writer.acting_agent.as_deref())?;
    let said = |who: Option<&str>| who.unwrap_or(UNKNOWN).to_string();
    Ok(LastWritten {
        writes_for: said(person),
        through: said(agent),
        brought_in: writer.origin == StampOrigin::Imported && !writer.is_unknown(),
    })
}

/// The agent a write went through: the one named, or the writer where that is itself an agent, which then wrote in its own
/// name.
pub(crate) fn through<'a, R: Reader + ?Sized>(
    reader: &R,
    person: Option<&'a str>,
    agent: Option<&'a str>,
) -> Result<Option<&'a str>, GraphError> {
    match (agent, person) {
        (Some(agent), _) => Ok(Some(agent)),
        (None, Some(who)) if is_an_agent(reader, who)? => Ok(Some(who)),
        _ => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use graph::props;
    use graph::stand_in::StandInReader;

    use super::*;

    #[test]
    fn who_was_not_named_is_said_and_an_agent_in_its_own_name_is_the_one_it_went_through() {
        let person = props! {"name" => "Mia", "kind" => "person"};
        let agent = props! {"name" => "Bot", "kind" => "automated_agent"};
        let held = StandInReader::new()
            .with_record("Contributor", "who:mia", person)
            .with_record("Contributor", "who:bot", agent);
        let id = |name: &str| (name != "-").then(|| format!("who:{name}"));
        for (writes_for, acting, origin, says) in [
            (
                "-",
                "-",
                StampOrigin::Written,
                ("unknown", "unknown", false),
            ),
            (
                "-",
                "-",
                StampOrigin::Imported,
                ("unknown", "unknown", false),
            ),
            (
                "mia",
                "-",
                StampOrigin::Written,
                ("who:mia", "unknown", false),
            ),
            (
                "mia",
                "bot",
                StampOrigin::Written,
                ("who:mia", "who:bot", false),
            ),
            (
                "bot",
                "-",
                StampOrigin::Written,
                ("who:bot", "who:bot", false),
            ),
            (
                "-",
                "bot",
                StampOrigin::Imported,
                ("unknown", "who:bot", true),
            ),
            (
                "gone",
                "-",
                StampOrigin::Imported,
                ("who:gone", "unknown", true),
            ),
        ] {
            let writer = LastWriter {
                writes_for: id(writes_for),
                acting_agent: id(acting),
                origin,
            };
            let said = of(&held, &writer).expect("read");
            let said = (
                said.writes_for.as_str(),
                said.through.as_str(),
                said.brought_in,
            );
            assert_eq!(said, says, "{writes_for} {acting}");
        }
    }
}
