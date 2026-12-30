//! A stand-in for what this module asks of the modules below: how a planned thing stands is what its record says under
//! `reads`, and nothing is worked out from links, so these tests hold what is made of an answer and not the answer. A
//! write asked of `kinds` writes its one record or link plainly, with no check of its own.

use checks::ChecksError;
use checks::delivered::{NotWanted, Reads, ReadsDelivery};
use graph::stand_in::{StandInBatch, StandInDesign, StandInReader};
use graph::{
    ById, Expect, GraphError, Properties, Reader, Record, Value, Writer, WriterFacts, props,
};
use kinds::Refused;
use kinds::change_event::ScopeChange;
use kinds::epoch::{AddEpoch, Asks, Written};
use kinds::typed_links::link_tools::{DependsOn, Linked};
use kinds::typed_links::schedule::{Plan, ScheduleFor, modality_of_claim};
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

    /// On the record once a snapshot of it is filed.
    fn plan_is_recorded(view: &dyn Reader, moment: &str) -> Result<bool, Refused> {
        Ok(!Self::snapshots_of(view, moment)?.is_empty())
    }

    fn withdrawn_by(view: &dyn Reader, moment: &str) -> Result<Option<String>, GraphError> {
        Ok(match view.record_by_id(moment)? {
            ById::One(r) if marked(&r) == "withdrawn" => Some("'dec:the-owner'".into()),
            _ => None,
        })
    }

    fn plan_the_epoch(
        batch: &mut dyn Writer,
        args: AddEpoch,
        _: &[String],
        ask: &mut Asks<'_>,
    ) -> Result<Written, Refused> {
        let had = batch.record(record::DESIGN_EPOCH, &args.id)?;
        let status = had
            .as_ref()
            .and_then(|r| r.properties.get("status")?.as_str());
        ask(&*batch, status.unwrap_or("planned"))?;
        if had.is_none() {
            let p = props! {"name" => args.id.clone(), "epoch_type" => "milestone", "status" => "planned"};
            batch.put_record(record::DESIGN_EPOCH, &args.id, p, Expect::New)?;
        }
        let record = batch.record(record::DESIGN_EPOCH, &args.id)?.unwrap();
        Ok(Written {
            record,
            unset: Vec::new(),
        })
    }

    fn schedule(batch: &mut dyn Writer, a: ScheduleFor) -> Result<Linked, Refused> {
        let p = props! {"modality" => a.modality.unwrap_or_default()};
        let from = a.item_type.unwrap_or_default();
        linked(
            batch,
            link::SCHEDULED_FOR,
            (&from, &a.item_id),
            &a.target_id,
            p,
        )
    }

    fn need(batch: &mut dyn Writer, a: DependsOn) -> Result<Linked, Refused> {
        let from = a.from_type.unwrap_or_default();
        let to = a.to_type.unwrap_or_default();
        let (t, p) = (link::DEPENDS_ON, Properties::new());
        batch.put_link(t, &from, &a.from_id, &to, &a.to_id, p)?;
        answer(&*batch, t, &a.from_id, &a.to_id)
    }

    fn may_approve(
        _: &dyn Writer,
        who: &str,
        tool: &str,
    ) -> Result<Result<(), String>, GraphError> {
        Ok(match who {
            "who:owner" => Ok(()),
            _ => Err(format!("`{tool}`: '{who}' may not")),
        })
    }

    fn approved_by(
        batch: &mut dyn Writer,
        epoch_id: &str,
        who: &str,
        _: Option<&str>,
    ) -> Result<Result<(), String>, GraphError> {
        let (t, epoch) = (link::AUTHORED_BY, record::DESIGN_EPOCH);
        let p = props! {"role" => "approver"};
        batch.put_link(t, epoch, epoch_id, record::CONTRIBUTOR, who, p)?;
        Ok(Ok(()))
    }

    fn snapshot(batch: &mut dyn Writer, at: &str, epoch: &Record) -> Result<String, GraphError> {
        let id = format!("snap:{at}:{}", epoch.id);
        let p = props! {"target_type" => epoch.record_type.clone(), "target_id" => epoch.id.clone(), "state" => "{}"};
        batch.put_record(record::SNAPSHOT, &id, p, Expect::New)?;
        let (t, to) = (link::HAS_SNAPSHOT, record::SNAPSHOT);
        batch.put_link(t, &epoch.record_type, &epoch.id, to, &id, Properties::new())?;
        Ok(id)
    }

    fn take_off(batch: &mut dyn Writer, moment: &str, items: &[&str]) -> Result<(), Refused> {
        assert!(Self::plan_is_recorded(&*batch, moment)?);
        for item in items {
            batch.delete_link(link::SCHEDULED_FOR, item, moment)?;
        }
        Ok(())
    }

    fn set_closed(
        batch: &mut dyn Writer,
        epoch: &Record,
        status: &str,
        reason: Option<&str>,
        superseded_by: Option<&str>,
    ) -> Result<(), Refused> {
        let mut p = props! {"status" => status.to_string()};
        for (k, v) in [("close_reason", reason), ("superseded_by", superseded_by)] {
            if let Some(v) = v {
                p.insert(k.into(), graph::Value::String(v.to_string()));
            }
        }
        batch.change_record(record::DESIGN_EPOCH, &epoch.id, p, &[])?;
        Ok(())
    }

    fn record_scope_change(
        batch: &mut dyn Writer,
        id: &str,
        change: ScopeChange<'_>,
    ) -> Result<String, Refused> {
        let p = props! {"name" => change.name.to_string(), "summary" => change.summary.to_string(), "change_type" => "scope_change"};
        batch.put_record(record::CHANGE_EVENT, id, p, Expect::New)?;
        Ok(id.to_string())
    }

    fn changed(
        batch: &mut dyn Writer,
        event: &str,
        record_type: &str,
        id: &str,
    ) -> Result<(), Refused> {
        let p = props! {"action" => "modified"};
        let from = record::CHANGE_EVENT;
        Ok(batch
            .put_link(link::CHANGED, from, event, record_type, id, p)
            .map(|_| ())?)
    }

    fn pin(batch: &mut dyn Writer, event: &str, at: &str) -> Result<(), Refused> {
        let p = Properties::new();
        linked(batch, link::AT_EPOCH, (record::CHANGE_EVENT, event), at, p).map(|_| ())
    }
}

/// A link drawn to a moment, and what the write of it answers.
fn linked(
    batch: &mut dyn Writer,
    t: &str,
    (from_type, from): (&str, &str),
    moment: &str,
    p: Properties,
) -> Result<Linked, Refused> {
    batch.put_link(t, from_type, from, record::DESIGN_EPOCH, moment, p)?;
    answer(&*batch, t, from, moment)
}

/// A link as it now stands, which is what drawing one answers.
fn answer(view: &dyn Writer, t: &str, from: &str, to: &str) -> Result<Linked, Refused> {
    Ok(Linked::Link(view.link(t, from, to)?.unwrap()))
}

/// A design over what `d` holds, and a batch on it.
pub fn written(d: StandInReader) -> (StandInDesign, StandInBatch) {
    let settings = graph::settings(schema::the_schema());
    let d = StandInDesign::new("0123456789abcdef", d.with_settings(settings));
    let wait = std::time::Duration::from_secs(1);
    let b = d.batch(wait, WriterFacts::nobody("test")).unwrap();
    (d, b)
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
