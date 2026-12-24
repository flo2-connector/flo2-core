//! A boundary with one side only: relied on and supplied by nothing, or supplied and used by nothing. A boundary
//! the design requires from outside is left alone. Asked only once boundaries exist.
//!
//! Drawn from reflow2 0.105.0's `detect.rs` (`detect_interface_pairing`), with its words and severities.

use super::common::{name_of, text};
use super::stands::{Stands, that_stands_of};
use crate::check::{Check, ChecksError, Ran, Reading};
use crate::finding::{Finding, Scope};
use crate::names::FindingName;
use crate::shared::{SharedResult, live_records};
use schema::names;

/// The interface-pairing check.
#[derive(Debug)]
pub(crate) struct InterfacePairing;

impl Check for InterfacePairing {
    fn name(&self) -> &'static str {
        "interface_pairing"
    }

    fn raises(&self) -> &'static [FindingName] {
        &[
            FindingName::UnprovidedInterface,
            FindingName::UnconsumedInterface,
        ]
    }

    fn needs(&self) -> &'static [SharedResult] {
        &[SharedResult::Population]
    }

    fn run(&self, reading: &Reading<'_>) -> Result<Ran, ChecksError> {
        let (view, views) = (reading.view, reading.views);
        if reading.shared.population(view, views)?.interfaces == 0 {
            return Ok(Ran::Findings(Vec::new()));
        }
        let stands = Stands::of(view, Some(views));
        let mut found = Vec::new();
        for iface in live_records(view, views, names::record::INTERFACE)? {
            if text(&iface.properties, "designation") == Some("required") {
                continue;
            }
            // A withdrawn part supplies nothing and relies on nothing (the owner's word of 2026-12-23).
            let provided = stands.far_ends(&iface.id, names::link::PROVIDES)?;
            let consumed = stands.far_ends(&iface.id, names::link::CONSUMES)?;
            let (providers, consumers) = (provided.stand.len(), consumed.stand.len());
            let name = name_of(&iface);
            if providers == 0 && consumers > 0 {
                found.push(Finding::new(
                    FindingName::UnprovidedInterface,
                    Scope::Component,
                    0.72,
                    format!("Nothing supplies “{name}”, but {consumers} part(s) rely on it"),
                    format!(
                        "{consumers} part(s) expect “{name}” to be there, but no part of the design provides it — which one should?"
                    ),
                    vec![iface.id.clone()],
                    3,
                    format!(
                        "Interface '{}' has 0 incoming PROVIDES{} and {consumers} incoming CONSUMES.",
                        iface.id,
                        that_stands_of(&provided)
                    ),
                ));
            } else if consumers == 0 && providers > 0 {
                found.push(Finding::new(
                    FindingName::UnconsumedInterface,
                    Scope::Component,
                    0.35,
                    format!("Nothing uses “{name}”"),
                    format!(
                        "“{name}” is offered but nothing in the design uses it — is it for outside users, or left over?"
                    ),
                    vec![iface.id.clone()],
                    2,
                    format!(
                        "Interface '{}' has {providers} incoming PROVIDES and 0 incoming CONSUMES{}.",
                        iface.id,
                        that_stands_of(&consumed)
                    ),
                ));
            }
        }
        Ok(Ran::Findings(found))
    }
}
