//! What the steps around a call ask of the modules below, where the ask reads or writes a design or is of the program's
//! own list of tools (detailed design 12, section 3, "What the steps ask of the modules below"). The rest of what they use
//! of `tools`, `hub`, `graph` and `kinds` is plain: a value, or a function of its arguments alone.
//!
//! The program runs on [`crate::AsItRuns`], which asks the real modules and decides nothing. A test of the steps answers
//! this trait itself, with tools and an open design of its own, so a stage is tested with nothing real below it.

use std::collections::BTreeSet;
use std::fmt::Debug;

use graph::{Beside, GraphError, StopSignal, WriterFacts};
use hub::clock::Clock;
use hub::far::{NamedElsewhere, Until};
use hub::finder::{Exports, Finder, Held, NotFound};
use hub::picture::Picture;
use hub::place::{OpenAcross, Places};
use hub::tied::Tied;
use hub::twice::HeldElsewhere;
use hub::walk::Carried;
use kinds::common::held_elsewhere::Written;
use serde_json::{Map, Value};
use tools::answer::Answer;
use tools::as_read::AsRead;
use tools::held_elsewhere::Made;
use tools::increment::{Said, Wrote};
use tools::served::{Opened, Tool};

/// An argument of a call, by its name.
pub type Argument<'a, 'b> = &'b dyn Fn(&str) -> Option<&'a Value>;

/// What the steps around a call ask of the modules below them.
pub trait Below: Debug + Send + Sync + 'static {
    /// An open design.
    type Design: Opened;

    /// What the designs of one call rest on in others, read as each comes to run (`hub`).
    type Far<'a>;

    /// The walks of one call through a hub, carried on into its other designs (`hub`).
    type Walks<'a>;

    // Of `tools`.

    /// Every served tool, in the order the list gives them.
    fn served(&self) -> &'static [Tool<Self::Design>];

    /// The fixed part of the opening text.
    fn fixed_text(&self) -> &'static str;

    /// That no tool has this name, and what the name was near.
    fn not_served(&self, name: &str) -> String;

    /// Why a write is refused for what it says it read, asked of its batch before anything is written; `None` when every
    /// record is as it was read.
    fn read_since(
        &self,
        batch: &<Self::Design as Opened>::Batch,
        sent: &AsRead,
    ) -> Result<Option<String>, GraphError>;

    /// What a write's reply says of the records it wrote, asked of its batch before the commit.
    fn written(&self, batch: &<Self::Design as Opened>::Batch)
    -> Result<Option<Value>, GraphError>;

    /// The answer of a write with the numbers it set off, asked of the batch it wrote in, before the commit.
    fn worked_out_again(&self, batch: &<Self::Design as Opened>::Batch, answer: Answer) -> Answer;

    /// The answer of a write with what it turned refuted, asked of the batch it wrote in, before the commit.
    fn now_refuted(&self, batch: &<Self::Design as Opened>::Batch, answer: Answer) -> Answer;

    /// The answer in place of a write whose session goes on from an increment that is finished and not marked, asked of the
    /// batch the write is made in.
    fn goes_on(
        &self,
        batch: &<Self::Design as Opened>::Batch,
        said: &Said,
        held: &tools::increment::Held,
    ) -> Option<Answer>;

    /// The same of a call that leaves nothing, asked of the design as it stands.
    fn goes_on_as_it_is(
        &self,
        view: &<Self::Design as Opened>::View,
        said: &Said,
        held: &tools::increment::Held,
    ) -> Option<Answer>;

    /// What a write's reply says about the increment, and what the session holds from now on. `found` is the design as
    /// the write found it.
    fn increment(
        &self,
        view: &<Self::Design as Opened>::View,
        found: Option<&<Self::Design as Opened>::View>,
        tool: &str,
        wrote: &Wrote,
        said: &Said,
        held: &tools::increment::Held,
    ) -> (Option<Map<String, Value>>, tools::increment::Held);

    /// What a write left unanswered, and what the reading took of its allowance.
    fn left_unanswered(
        &self,
        view: &<Self::Design as Opened>::View,
        wrote: &Wrote,
    ) -> (Option<Value>, u64);

    /// What a write made that may belong to one design below.
    fn may_belong_lower(
        &self,
        view: &<Self::Design as Opened>::View,
        wrote: &Wrote,
    ) -> Option<Value>;

    /// The functions a write left with no module delivering them.
    fn with_no_module(&self, view: &<Self::Design as Opened>::View, wrote: &Wrote)
    -> Option<Value>;

    /// What a write made that another design may hold already, read in the design that now holds it.
    fn written_once(&self, view: &<Self::Design as Opened>::View, made: &Made) -> Vec<Written>;

    /// The walk a call makes of `design`, before it is carried on; `None` when there is none to carry.
    fn set_out(
        &self,
        design: &Self::Design,
        view: &<Self::Design as Opened>::View,
        argument: Argument<'_, '_>,
    ) -> Result<Option<Carried>, String>;

    // Of `kinds`.

    /// Whether the writer and the acting agent are contributors the design holds, or the words that refuse the write.
    fn check_writer(
        &self,
        view: &<Self::Design as Opened>::View,
        facts: &WriterFacts,
    ) -> Result<Result<(), String>, GraphError>;

    /// Credit the writer for the records the batch named.
    fn credit(&self, batch: &mut <Self::Design as Opened>::Batch) -> Result<(), GraphError>;

    // Of `hub`.

    /// Nothing read yet of other designs, for the call whose finder this is; `named` is what a write names of them.
    fn far_ends<'a>(
        &self,
        finder: &'a dyn Finder<Self::Design>,
        named: NamedElsewhere,
    ) -> Self::Far<'a>;

    /// What goes beside the design `id`, when this call has read for it.
    fn known(&self, far: &Self::Far<'_>, id: &str) -> Option<Beside>;

    /// Read what `design` rests on in others, and answer what goes beside it.
    fn read_for_the_one_here(
        &self,
        far: &mut Self::Far<'_>,
        id: &str,
        design: &Self::Design,
        until: &Until,
    ) -> Result<Option<Beside>, NotFound>;

    /// The same for a design the finder gave, let go while the others are read.
    fn read_for_one_held(
        &self,
        far: &mut Self::Far<'_>,
        id: &str,
        held: Box<dyn Held<Self::Design>>,
        until: &Until,
    ) -> Result<Box<dyn Held<Self::Design>>, NotFound>;

    /// The walks of a call whose finder this is; `None` when the design it came to is no hub.
    fn walks<'a>(
        &self,
        finder: &'a dyn Finder<Self::Design>,
        clock: Clock,
        stop: StopSignal,
    ) -> Option<Self::Walks<'a>>;

    /// Carry a walk on into the hub's other designs.
    fn carry_on(&self, walks: &mut Self::Walks<'_>, far: &mut Self::Far<'_>, carried: &mut Carried);

    /// What the designs a call may read say of one another; `None` where it can reach no other than `here`, the one it
    /// came to.
    fn places(
        &self,
        finder: &dyn Finder<Self::Design>,
        here: &str,
        until: &Until,
    ) -> Option<Places>;

    /// What is open in each design of the hub whose finder this is; `None` when the design it came to is no hub.
    fn open_across(&self, finder: &dyn Finder<Self::Design>, until: &Until) -> Option<OpenAcross>;

    /// What ties the designs that `here` pins together; `None` where that is no hub on a person's own machine.
    fn tied(&self, finder: &dyn Finder<Self::Design>, here: &str, until: &Until) -> Option<Tied>;

    /// What a page of the design `here` and those it pins is drawn from; with `standing`, how each
    /// stands too. `Err` says why `here` could not be read.
    fn picture(
        &self,
        finder: &dyn Finder<Self::Design>,
        here: &str,
        standing: bool,
        until: &Until,
    ) -> Result<Picture, String>;

    /// What the hub's other designs hold already of what a write made in the design `of`; `here` is the design the call
    /// came to.
    fn held_elsewhere(
        &self,
        finder: &dyn Finder<Self::Design>,
        here: &str,
        of: &str,
        written: &[Written],
        until: &Until,
    ) -> HeldElsewhere;

    /// The refusal of a write whose links name records of a pinned design that its export does not hold.
    fn links_to_nothing(
        &self,
        design: &Self::Design,
        exports: &dyn Exports,
        argument: Argument<'_, '_>,
    ) -> Result<Option<String>, GraphError>;

    /// Mark the ids in a reply that are `member`'s own, read through `view`; `passed` came with its mark.
    fn mark(
        &self,
        member: &str,
        view: &<Self::Design as Opened>::View,
        passed: &BTreeSet<String>,
        reply: &mut Value,
    );

    /// The same in the words of a refusal.
    fn mark_words(
        &self,
        member: &str,
        view: &<Self::Design as Opened>::View,
        passed: &BTreeSet<String>,
        words: &str,
    ) -> String;
}
