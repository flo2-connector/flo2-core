//! The stand-in's answer to what the tools ask of `sysml`.

use graph::Reader;
use sysml::{NotTranslated, Report, Translated};
use tools::below::Translates;
use views::Kept;

use crate::stand_ins::{StandsIn, stored};

impl Translates for StandsIn {
    fn in_sysml(
        _view: &dyn Reader,
        _kept: &dyn Kept,
        named: &str,
    ) -> Result<Translated, NotTranslated> {
        stored("in_sysml", named)?;
        let mut report = Report::default();
        report.records.held = 3;
        Ok(Translated {
            text: format!("package '{named}' {{\n}}\n"),
            report,
        })
    }
}
