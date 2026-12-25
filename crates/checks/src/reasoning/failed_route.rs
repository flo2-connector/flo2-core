//! A route that was tried and fails, read whole: what was tried, the claim it was a route to, the step at which it fails
//! and why, and what it rests on.
//!
//! It records the space ruled out. It supports nothing and refutes nothing, and what it names it names by property, so
//! that no reading and no walk crosses it.
//!
//! Drawn from reflow2 0.105.0's `failed_route.rs` (`FailedRouteReading`, `RouteRecord`, `failed_route_reading`,
//! `route_record`), with its words. Nothing differs.

use graph::{ById, Record};
use schema::names::record;

use super::links::Reasoning;
use super::says::{self, text, trimmed};
use super::statement::StatementReading;
use crate::check::ChecksError;

/// A record a failed route names, with what the design holds of it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub(crate) struct RouteRecord {
    pub id: String,
    /// Its type, when one record holds the id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub node_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Whether the design holds no such record.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub not_in_the_design: bool,
}

/// One failed route.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct FailedRouteReading {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// What was tried: its statement.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tried: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub route_to: Option<RouteRecord>,
    /// The claim it is read under, when that is not `route_to`: a route to a step is read under what the step concludes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read_under: Option<String>,
    /// The step at which it fails, in words.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fails_at: Option<String>,
    /// That step, or that statement, as a record.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fails_at_step: Option<RouteRecord>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fails_because: Option<String>,
    /// The natural condition under which it would go through.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub would_hold_if: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rests_on: Vec<RouteRecord>,
    /// Which of its parts it does not record.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub missing: Vec<&'static str>,
    pub names_step_and_reason: bool,
    /// How the record reads as a statement, and why.
    pub reads: &'static str,
    pub why: String,
}

impl Reasoning<'_> {
    /// The failed route, whose statement reads `statement`, read whole; none for any other record.
    pub(super) fn failed_route_read(
        &self,
        of: &Record,
        statement: Option<&StatementReading>,
    ) -> Result<Option<FailedRouteReading>, ChecksError> {
        let properties = &of.properties;
        if of.record_type != record::REQUIREMENT || says::kind(properties) != Some("failed_route") {
            return Ok(None);
        }
        let said = |key: &str| trimmed(properties, key).map(str::to_string);
        let named = |key: &str| {
            trimmed(properties, key)
                .map(|id| self.route_record(id))
                .transpose()
        };
        let route_to = named("route_to")?;
        let read_under = self
            .route_claim(properties)?
            .filter(|claim| route_to.as_ref().is_none_or(|r| r.id != *claim));
        let fails_at_step = named("fails_at_step")?;
        let rests_on = says::list(properties, "route_rests_on")
            .iter()
            .map(|id| self.route_record(id))
            .collect::<Result<Vec<_>, _>>()?;
        let (fails_at, fails_because) = (said("fails_at"), said("fails_because"));
        let names_step = fails_at.is_some() || fails_at_step.is_some();
        let parts = [
            ("route_to", route_to.is_some()),
            ("fails_at", names_step),
            ("fails_because", fails_because.is_some()),
            ("route_rests_on", !rests_on.is_empty()),
        ];
        Ok(Some(FailedRouteReading {
            id: of.id.clone(),
            name: said("name"),
            tried: said("statement"),
            route_to,
            read_under,
            fails_at,
            fails_at_step,
            names_step_and_reason: names_step && fails_because.is_some(),
            fails_because,
            would_hold_if: said("would_hold_if"),
            rests_on,
            missing: parts
                .iter()
                .filter(|(_, there)| !there)
                .map(|(part, _)| *part)
                .collect(),
            reads: statement.map_or("failed_route", |s| s.reads),
            why: statement.map(|s| s.why.clone()).unwrap_or_default(),
        }))
    }

    fn route_record(&self, id: &str) -> Result<RouteRecord, ChecksError> {
        let held = self.held(id)?;
        let name = held
            .as_ref()
            .and_then(|r| text(&r.properties, "name").map(str::to_string));
        Ok(RouteRecord {
            id: id.to_string(),
            not_in_the_design: held.is_none()
                && matches!(self.view.record_by_id(id)?, ById::Absent),
            node_type: held.map(|r| r.record_type.clone()),
            name,
        })
    }
}
