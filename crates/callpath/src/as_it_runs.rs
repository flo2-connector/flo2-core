//! The call path as the program runs it: what the steps ask of the modules below ([`Below`]), asked of the real ones, and
//! what is passed up to `host` as `tools` offers it. Each function here is one ask handed on, and this file decides
//! nothing: `crates/host/tests/tested_alone.rs` holds it to that, and holds the module's other files to naming nothing real.

use std::collections::BTreeSet;

use graph::{Batch, Beside, GraphError, Reader, StopSignal, View, WriterFacts};
use hub::clock::Clock;
use hub::far::{FarEnds, NamedElsewhere, Until};
use hub::finder::{Exports, Finder, Held, NotFound};
use hub::picture::Picture;
use hub::place::{OpenAcross, Places};
use hub::tied::Tied;
use hub::together::Its;
use hub::twice::HeldElsewhere;
use hub::walk::{Carried, Walks};
use kinds::common::held_elsewhere::Written;
use serde_json::{Map, Value};
use tools::answer::Answer;
use tools::as_read::AsRead;
use tools::held_elsewhere::Made;
use tools::increment::{Said, Wrote};
use tools::served::Tool;

pub use tools::assemble::Assembled as OpenDesign;
pub use tools::exported::{Export, ExportFiles, Joined, join};
pub use tools::served::Folders;
pub use tools::skill_offers::{SkillOffer, skill_offers};
pub use tools::{key_spaces, look_first, put_together};

use crate::below::{Argument, Below};
use crate::stages::{Program, StepFour};

/// The real modules below.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AsItRuns;

impl Program {
    /// Make the call path for the tools that are served, every stage kept.
    pub fn new(version: &'static str) -> Result<Self, String> {
        Self::leaving_out(version, &[])
    }

    /// Make the call path with these stages marked "step 4" left out: for the check that a stage can be left out
    /// without changing another (interface 7, rule 9). The program runs `new`.
    pub fn leaving_out(version: &'static str, left_out: &[StepFour]) -> Result<Self, String> {
        Self::over(AsItRuns, version, left_out)
    }
}

impl Below for AsItRuns {
    type Design = OpenDesign;
    type Far<'a> = FarEnds<'a, OpenDesign>;
    type Walks<'a> = Walks<'a, OpenDesign>;

    fn served(&self) -> &'static [Tool] {
        tools::served_tools()
    }

    fn fixed_text(&self) -> &'static str {
        tools::opening::fixed_text()
    }

    fn not_served(&self, name: &str) -> String {
        tools::unknown_tool::refused(name)
    }

    fn read_since(&self, batch: &Batch, sent: &AsRead) -> Result<Option<String>, GraphError> {
        tools::as_read::refused::<tools::AsItRuns>(batch, sent)
    }

    fn written(&self, batch: &Batch) -> Result<Option<Value>, GraphError> {
        tools::as_read::written::<tools::AsItRuns>(batch)
    }

    fn worked_out_again(&self, batch: &Batch, answer: Answer) -> Answer {
        tools::worked_out::said::<tools::AsItRuns>(batch, answer)
    }

    fn now_refuted(&self, batch: &Batch, answer: Answer) -> Answer {
        tools::now_refuted::said::<tools::AsItRuns>(batch, answer)
    }

    fn goes_on(&self, batch: &Batch, said: &Said, held: &tools::increment::Held) -> Option<Answer> {
        tools::increment::refused::<tools::AsItRuns>(batch, said, held)
    }

    fn goes_on_as_it_is(
        &self,
        view: &View,
        said: &Said,
        held: &tools::increment::Held,
    ) -> Option<Answer> {
        tools::increment::refused::<tools::AsItRuns>(view, said, held)
    }

    fn increment(
        &self,
        view: &View,
        found: Option<&View>,
        tool: &str,
        wrote: &Wrote,
        said: &Said,
        held: &tools::increment::Held,
    ) -> (Option<Map<String, Value>>, tools::increment::Held) {
        tools::increment::after_a_write::<tools::AsItRuns>(
            view,
            found.map(|v| v as &dyn Reader),
            tool,
            wrote,
            said,
            held,
        )
    }

    fn left_unanswered(&self, view: &View, wrote: &Wrote) -> (Option<Value>, u64) {
        tools::left_unanswered::after_a_write::<tools::AsItRuns>(view, wrote)
    }

    fn may_belong_lower(&self, view: &View, wrote: &Wrote) -> Option<Value> {
        tools::may_belong_lower::after_a_write::<tools::AsItRuns>(view, wrote)
    }

    fn with_no_module(&self, view: &View, wrote: &Wrote) -> Option<Value> {
        tools::with_no_module::after_a_write::<tools::AsItRuns>(view, wrote)
    }

    fn written_once(&self, view: &View, made: &Made) -> Vec<Written> {
        tools::held_elsewhere::written::<tools::AsItRuns>(view, made)
    }

    fn set_out(
        &self,
        design: &OpenDesign,
        view: &View,
        argument: Argument<'_, '_>,
    ) -> Result<Option<Carried>, String> {
        tools::on_checks::propagate::set_out(design, view, argument)
    }

    fn check_writer(
        &self,
        view: &View,
        facts: &WriterFacts,
    ) -> Result<Result<(), String>, GraphError> {
        kinds::common::credit::check_writer(view, facts)
    }

    fn credit(&self, batch: &mut Batch) -> Result<(), GraphError> {
        kinds::common::credit::credit(batch)
    }

    fn far_ends<'a>(
        &self,
        finder: &'a dyn Finder<OpenDesign>,
        named: NamedElsewhere,
    ) -> FarEnds<'a, OpenDesign> {
        hub::far::far_ends_of_a_write(finder, named)
    }

    fn known(&self, far: &FarEnds<'_, OpenDesign>, id: &str) -> Option<Beside> {
        hub::far::known(far, id)
    }

    fn read_for_the_one_here(
        &self,
        far: &mut FarEnds<'_, OpenDesign>,
        id: &str,
        design: &OpenDesign,
        until: &Until,
    ) -> Result<Option<Beside>, NotFound> {
        hub::far::read_for_the_one_here(far, id, design, until)
    }

    fn read_for_one_held(
        &self,
        far: &mut FarEnds<'_, OpenDesign>,
        id: &str,
        held: Box<dyn Held<OpenDesign>>,
        until: &Until,
    ) -> Result<Box<dyn Held<OpenDesign>>, NotFound> {
        hub::far::read_for_one_held(far, id, held, until)
    }

    fn walks<'a>(
        &self,
        finder: &'a dyn Finder<OpenDesign>,
        clock: Clock,
        stop: StopSignal,
    ) -> Option<Walks<'a, OpenDesign>> {
        hub::walk::walks_of_a_call(finder, clock, stop)
    }

    fn carry_on(
        &self,
        walks: &mut Walks<'_, OpenDesign>,
        far: &mut FarEnds<'_, OpenDesign>,
        carried: &mut Carried,
    ) {
        hub::walk::carry_on(walks, far, carried);
    }

    fn places(&self, finder: &dyn Finder<OpenDesign>, here: &str, until: &Until) -> Option<Places> {
        hub::place::places(finder, here, until)
    }

    fn open_across(&self, finder: &dyn Finder<OpenDesign>, until: &Until) -> Option<OpenAcross> {
        hub::place::open_across(finder, until)
    }

    fn tied(&self, finder: &dyn Finder<OpenDesign>, here: &str, until: &Until) -> Option<Tied> {
        hub::tied::tied(finder, here, until)
    }

    fn picture(
        &self,
        finder: &dyn Finder<OpenDesign>,
        here: &str,
        standing: bool,
        until: &Until,
    ) -> Result<Picture, String> {
        hub::picture::picture(finder, here, standing, until)
    }

    fn held_elsewhere(
        &self,
        finder: &dyn Finder<OpenDesign>,
        here: &str,
        of: &str,
        written: &[Written],
        until: &Until,
    ) -> HeldElsewhere {
        hub::twice::held_elsewhere(finder, here, of, written, until)
    }

    fn links_to_nothing(
        &self,
        design: &OpenDesign,
        exports: &dyn Exports,
        argument: Argument<'_, '_>,
    ) -> Result<Option<String>, GraphError> {
        hub::pins::links_to_nothing(|| design.pins(), exports, argument)
    }

    fn mark(&self, member: &str, view: &View, passed: &BTreeSet<String>, reply: &mut Value) {
        Its::new(member, view, passed).mark(reply);
    }

    fn mark_words(
        &self,
        member: &str,
        view: &View,
        passed: &BTreeSet<String>,
        words: &str,
    ) -> String {
        Its::new(member, view, passed).mark_words(words)
    }
}
