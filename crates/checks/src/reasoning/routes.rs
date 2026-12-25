//! The routes that fail, over a part of a design that was read: each under the claim it was a route to, and a tally of them
//! all.
//!
//! Drawn from reflow2 0.105.0's `failed_route.rs` (`FailedRoutesRead`, `RoutesToward`, `FAILED_ROUTES_NOTE`,
//! `failed_route_ids`, `failed_routes_over`), with its words. What differs is the second named difference of this unit: a
//! route an accepted decision has withdrawn, or one marked `dropped`, is in no list and no count.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use graph::Value;
use schema::names::record;

use super::claim::ClaimReading;
use super::failed_route::FailedRouteReading;
use super::links::Reasoning;
use crate::check::ChecksError;

/// The `statement_kind` of such a record.
pub(crate) const FAILED_ROUTE: &str = "failed_route";

/// What the tally means, carried with it.
const NOTE: &str = "FAILED ROUTES: routes tried toward a claim that fail, each a record of its own (statement_kind \
     `failed_route`): what was tried, the step at which it fails, why it fails there, and what it rests on. Each is read in \
     full under the claim it was a route to (that claim's `failed_routes`); one whose claim this read did not walk is read \
     in full here, under `read_here`. A failed route records the space ruled out: it supports nothing and refutes nothing, \
     so no claim reads proven, refuted, contested or open because of it, and it is never a gap or a debt. \
     `with_step_and_reason` counts the routes that name both the step at which they fail and why.";

/// The routes read under one claim.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct RoutesToward {
    pub claim: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub routes: Vec<String>,
}

/// The routes a read covers, tallied.
#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct FailedRoutesRead {
    pub total: usize,
    pub with_step_and_reason: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub without_step_or_reason: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub toward: Vec<RoutesToward>,
    /// Those whose claim this read did not come to, each whole.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub read_here: Vec<FailedRouteReading>,
    pub note: &'static str,
}

impl Reasoning<'_> {
    /// The claim each route that fails is read under, by the route's id: none for a route that names none the design holds.
    pub(super) fn failed_routes(&self) -> Result<BTreeMap<String, Option<String>>, ChecksError> {
        let kind = Value::from(FAILED_ROUTE);
        let routes = self
            .view
            .records_by_property(record::REQUIREMENT, "statement_kind", &kind)?;
        let mut out = BTreeMap::new();
        for route in routes {
            let route = route?;
            if !self.counts_nowhere(&route.id)? {
                let claim = self.route_claim(&route.properties)?;
                out.insert(route.id, claim);
            }
        }
        Ok(out)
    }

    /// Put each route toward one of these claims under it, and tally them. A read of the whole design covers every route; one
    /// of a single claim covers those toward the claims it read, and a route that is itself among them. None when it covers
    /// none.
    pub(crate) fn failed_routes_over(
        &self,
        claims: &mut [ClaimReading],
        is_whole: bool,
    ) -> Result<Option<FailedRoutesRead>, ChecksError> {
        let routes = self.failed_routes()?;
        if routes.is_empty() {
            return Ok(None);
        }
        let places: HashMap<String, usize> = claims
            .iter()
            .enumerate()
            .map(|(place, claim)| (claim.id.clone(), place))
            .collect();
        let mut read = FailedRoutesRead {
            total: 0,
            with_step_and_reason: 0,
            without_step_or_reason: Vec::new(),
            toward: Vec::new(),
            read_here: Vec::new(),
            note: NOTE,
        };
        let mut toward = BTreeSet::new();
        for (id, claim) in routes {
            self.goes_on()?;
            let place = claim.as_ref().and_then(|c| places.get(c)).copied();
            if !is_whole && place.is_none() && !places.contains_key(&id) {
                continue;
            }
            let Some(route) = self.one_failed_route(&id)? else {
                continue;
            };
            read.total += 1;
            if route.names_step_and_reason {
                read.with_step_and_reason += 1;
            } else {
                read.without_step_or_reason.push(id);
            }
            match place {
                Some(place) => {
                    toward.insert((claim, place));
                    claims[place].failed_routes.push(route);
                }
                None => read.read_here.push(route),
            }
        }
        for (_, place) in toward {
            let claim = &claims[place];
            read.toward.push(RoutesToward {
                claim: claim.id.clone(),
                name: claim.name.clone(),
                routes: claim.failed_routes.iter().map(|r| r.id.clone()).collect(),
            });
        }
        Ok((read.total > 0).then_some(read))
    }

    /// One route that fails, read whole.
    fn one_failed_route(&self, id: &str) -> Result<Option<FailedRouteReading>, ChecksError> {
        let Some(route) = self.get(record::REQUIREMENT, id)? else {
            return Ok(None);
        };
        let read = self.truth(id)?;
        let proof = self.proof(id, &read)?;
        let statement = self.statement(id, &read, proof.as_ref())?;
        self.failed_route_read(&route, statement.as_ref())
    }
}
