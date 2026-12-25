//! What a claim or a step was held to be over a period, and whether it was withdrawn since: accepted from one year to
//! another, and no more.
//!
//! Drawn from reflow2 0.105.0's `inference.rs` (`status_over_time`, `withdrawn_reading`, `StatusPeriod::period`), with
//! its words. What differs is the second named difference of this unit: a dated fact and an objection an accepted
//! decision has withdrawn count for nothing.

use std::collections::BTreeSet;

use schema::names::{link, record};

use super::links::Reasoning;
use super::reading::{StatusPeriod, WithdrawnReading};
use super::rules::Truth;
use super::says::text;
use crate::check::ChecksError;

impl StatusPeriod {
    /// The period in words: `1879–1890`, `since 1976`.
    fn period(&self) -> String {
        match (&self.from, &self.until) {
            (Some(from), Some(until)) => format!("{from}–{until}"),
            (Some(from), None) => format!("since {from}"),
            (None, Some(until)) => format!("until {until}"),
            (None, None) => "undated".to_string(),
        }
    }
}

impl Reasoning<'_> {
    /// Every status the record held over a period, the earliest first.
    pub(crate) fn status_over_time(&self, id: &str) -> Result<Vec<StatusPeriod>, ChecksError> {
        let facts = self.out_of(id, link::HAS_TEMPORAL_FACT)?;
        let facts: BTreeSet<String> = facts.into_iter().map(|l| l.to).collect();
        let mut out = Vec::new();
        for id in facts {
            let Some(fact) = self.get(record::TEMPORAL_FACT, &id)? else {
                continue;
            };
            let said = |key: &str| text(&fact.properties, key).map(str::to_string);
            if text(&fact.properties, "fact_type") != Some("status") || self.is_withdrawn(&id)? {
                continue;
            }
            out.push(StatusPeriod {
                says: said("name").or_else(|| said("statement")),
                from: said("valid_from"),
                until: said("valid_to"),
                fact: id,
            });
        }
        out.sort_by(|a, b| (&a.from, &a.fact).cmp(&(&b.from, &b.fact)));
        Ok(out)
    }

    /// How a record reads that does not hold now, and whose every period of holding a status has ended; none for any
    /// other. What withdrew it is every objection not answered against it or a step beneath it.
    pub(crate) fn withdrawn_reading(
        &self,
        id: &str,
    ) -> Result<Option<WithdrawnReading>, ChecksError> {
        let periods = self.status_over_time(id)?;
        let last = periods.iter().max_by_key(|p| (&p.until, &p.fact));
        let Some(last) = last.filter(|_| periods.iter().all(|p| p.until.is_some())) else {
            return Ok(None);
        };
        let now = self.truth(id)?;
        if now.truth == Truth::Holds {
            return Ok(None);
        }
        let mut targets = BTreeSet::from([id.to_string()]);
        if self.get(record::INFERENCE, id)?.is_some() {
            targets.extend(self.steps_under(id)?);
        } else {
            for step in self.concluding(id)? {
                targets.extend(self.steps_under(&step)?);
            }
        }
        let mut by = BTreeSet::new();
        for target in targets {
            for l in self.into(&target, link::CONTRADICTS)? {
                if text(&l.properties, "alignment") != Some("supporting")
                    && !self.is_withdrawn(&l.from)?
                    && self.truth(&l.from)?.truth != Truth::Fails
                {
                    by.insert(l.from);
                }
            }
        }
        let withdrawn_by: Vec<String> = by.into_iter().collect();
        let whose = if withdrawn_by.is_empty() {
            String::new()
        } else {
            format!(", withdrawn by {}", withdrawn_by.join(", "))
        };
        let why = format!(
            "withdrawn: it held {} ({}), and that ended{whose}; now {}",
            last.period(),
            last.says.as_deref().unwrap_or(&last.fact),
            now.why
        );
        Ok(Some(WithdrawnReading {
            held: last.period(),
            fact: last.fact.clone(),
            says: last.says.clone(),
            withdrawn_by,
            why,
        }))
    }
}
