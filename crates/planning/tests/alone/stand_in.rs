//! A stand-in for what this module asks of the modules below: how a planned thing stands is what its record says under
//! `reads`, and nothing is worked out from links, so these tests hold what is made of an answer and not the answer.

use checks::ChecksError;
use checks::delivered::{NotWanted, Reads, ReadsDelivery};
use graph::stand_in::StandInReader;
use graph::{ById, GraphError, Properties, Reader, Record, Value, props};
use kinds::typed_links::schedule::{Plan, modality_of_claim};
use planning::Below;
use schema::names::{link, record};
use views::Kept;
use views::stand_in::StandInKept;

/// The modules below, as these tests have them.
#[derive(Debug)]
pub struct Told;

/// What the records say of themselves.
struct AsMarked<'a>(&'a dyn Reader);

impl AsMarked<'_> {
    fn says(&self, id: &str) -> Result<String, ChecksError> {
        Ok(match self.0.record_by_id(id)? {
            ById::One(r) => marked(&r),
            _ => String::new(),
        })
    }
}

fn marked(r: &Record) -> String {
    let said = r.properties.get("reads").and_then(Value::as_str);
    said.unwrap_or_default().to_string()
}

impl ReadsDelivery for AsMarked<'_> {
    fn is_withdrawn(&self, id: &str) -> Result<bool, ChecksError> {
        Ok(self.says(id)? == "withdrawn")
    }
    fn not_wanted(&self, id: &str) -> Result<Option<NotWanted>, ChecksError> {
        Ok(match self.says(id)?.as_str() {
            "withdrawn" => Some(NotWanted::Withdrawn),
            "dropped" => Some(NotWanted::Dropped),
            _ => None,
        })
    }
    fn item_not_wanted(&self, _: &str, id: &str) -> Result<Option<NotWanted>, ChecksError> {
        self.not_wanted(id)
    }
    fn standing(&self, id: &str) -> Result<Reads, ChecksError> {
        Ok(match self.says(id)?.as_str() {
            "delivered" => Reads::Delivered(vec!["cap:by".into()]),
            "shows less" => Reads::Delivered(vec!["cap:less".into()]),
            "not said" => Reads::NotSaid,
            "in part" => Reads::InPart,
            "withdrawn" | "dropped" => Reads::NotWanted,
            _ => Reads::Not,
        })
    }
    fn rests_on_less(&self, _: &str, by: &[String]) -> Result<bool, ChecksError> {
        Ok(by == ["cap:less"])
    }
    fn pieces_that_stand(&self, id: &str) -> Result<Vec<String>, ChecksError> {
        let links = self.0.links_in(id, Some(link::DECOMPOSES))?;
        Ok(links.map(|l| l.map(|l| l.from)).collect::<Result<_, _>>()?)
    }
    fn is_built(&self, id: &str) -> Result<bool, ChecksError> {
        Ok(matches!(self.says(id)?.as_str(), "delivered" | "built"))
    }
    fn is_checked_somewhere(&self, id: &str) -> Result<bool, ChecksError> {
        Ok(matches!(self.says(id)?.as_str(), "delivered" | "checked"))
    }
    fn is_asked_whether_built(&self, id: &str) -> Result<bool, ChecksError> {
        Ok(self.says(id)? == "asked")
    }
    fn to_ask_whether_built(&self, id: &str) -> Result<Vec<String>, ChecksError> {
        Ok(match self.says(id)? == "asked" {
            true => vec!["cap:asked".into()],
            false => Vec::new(),
        })
    }
    fn waits_on_whether_built(&self, id: &str, _: usize) -> Result<bool, ChecksError> {
        Ok(self.says(id)? == "asked")
    }
    fn is_parked(&self, id: &str) -> Result<bool, ChecksError> {
        Ok(self.says(id)? == "parked")
    }
    fn is_concluded(&self, id: &str) -> Result<bool, ChecksError> {
        Ok(self.says(id)? == "concluded")
    }
    fn has_landed(&self, record: &Record) -> Result<bool, ChecksError> {
        Ok(marked(record) == "landed")
    }
    fn how_many_stand_out(&self, id: &str, t: &str) -> Result<usize, ChecksError> {
        Ok(self.0.links_out(id, Some(t))?.count())
    }
    fn how_many_stand_in(&self, id: &str, t: &str) -> Result<usize, ChecksError> {
        Ok(self.0.links_in(id, Some(t))?.count())
    }
}

impl Below for Told {
    fn delivery<'a>(view: &'a dyn Reader, _: Option<&'a dyn Kept>) -> Box<dyn ReadsDelivery + 'a> {
        Box::new(AsMarked(view))
    }

    fn plan_of(view: &dyn Reader, moment: &str) -> Result<Plan, GraphError> {
        let mut plan = Plan::new();
        for l in view.links_in(moment, Some(link::SCHEDULED_FOR))? {
            let l = l?;
            if let ById::One(r) = view.record_by_id(&l.from)? {
                plan.insert((r.record_type, r.id, modality_of_claim(&l)));
            }
        }
        Ok(plan)
    }

    fn snapshots_of(view: &dyn Reader, id: &str) -> Result<Vec<Record>, GraphError> {
        let mut found = Vec::new();
        for l in view.links_out(id, Some(link::HAS_SNAPSHOT))? {
            found.extend(view.record(record::SNAPSHOT, &l?.to)?);
        }
        Ok(found)
    }
}

pub fn kept(d: &StandInReader) -> StandInKept<'_> {
    StandInKept::over(d)
        .with_withdrawn_by(kinds::common::definitions::withdrawn_definition())
        .with_chains(kinds::common::definitions::chains_definition())
}

pub fn put(d: StandInReader, t: &str, id: &str, more: Properties) -> StandInReader {
    let mut p = props! {"name" => format!("The {id}")};
    p.extend(more);
    d.with_record(t, id, p)
}

/// An open increment, the `n`th in the line.
pub fn increment(d: StandInReader, id: &str, n: i64) -> StandInReader {
    let p = props! {"status" => "planned", "sequence" => n};
    put(d, record::DESIGN_EPOCH, id, p)
}

/// A requirement that reads so, required for the increment.
pub fn step(d: StandInReader, id: &str, reads: &str, epoch: &str) -> StandInReader {
    let p = props! {"reads" => reads.to_string(), "status" => "accepted"};
    put(d, record::REQUIREMENT, id, p).with_link(
        link::SCHEDULED_FOR,
        id,
        epoch,
        props! {"modality" => "required"},
    )
}
