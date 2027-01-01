//! `sysml`: turns a design into SysML version 2 text, with a report of everything that was left out or went only in part.
//! It only translates: it writes nothing into the design and opens no file.
//!
//! See `docs/modules.md` and `docs/detailed-design/` for what this module does and may use. Interface 20 says what it
//! offers and holds the table of which record and link becomes what; detailed design 17 says how this crate keeps it.

mod gather;
mod links;
mod names;
mod report;
mod text;
mod units;

use graph::{GraphError, Reader};
use views::{Kept, ViewsError};

pub use report::{FieldLeftOut, Report, Row, Tally};

/// A design in SysML.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Translated {
    /// SysML version 2 text: one package, the design's. The same design gives the same text.
    pub text: String,
    /// What the text does not hold.
    pub report: Report,
}

/// Why a design was not translated. Nothing of it is answered then.
#[derive(Debug)]
pub enum NotTranslated {
    /// Reading the design failed or was stopped.
    Read(GraphError),
    /// Whether a record is withdrawn could not be worked out.
    Kept(ViewsError),
}

impl std::fmt::Display for NotTranslated {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NotTranslated::Read(e) => e.fmt(f),
            NotTranslated::Kept(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for NotTranslated {}

impl From<GraphError> for NotTranslated {
    fn from(e: GraphError) -> Self {
        NotTranslated::Read(e)
    }
}

impl From<ViewsError> for NotTranslated {
    fn from(e: ViewsError) -> Self {
        NotTranslated::Kept(e)
    }
}

/// The design `view` reads, as SysML version 2 text. `kept` says which records are withdrawn; `named` is what the design
/// is called, for one that holds no Project.
pub fn translate(
    view: &dyn Reader,
    kept: &dyn Kept,
    named: &str,
) -> Result<Translated, NotTranslated> {
    let mut report = report::Counting::default();
    let mut gathered = gather::gather(view, kept, &mut report)?;
    links::place(view, &mut gathered, &mut report)?;
    let text = text::write(gathered, named, &mut report);
    Ok(Translated {
        text,
        report: report.done(),
    })
}
