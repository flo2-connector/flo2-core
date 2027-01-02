# Where flo2-core differs from reflow2 0.105.0

**The owner accepted flo2-core on 2026-12-23, at main 83473cb, from the first two parts below.** The full list is
under them: every difference, why, and where it was decided. It is kept up to date since: a test holds that every
row of [interface 10](interfaces/10-the-tools-as-a-client-sees-them.md), section 8, is on it
(`crates/host/tests/the_differences_are_listed.rs`).

## What a person or an agent would notice

**There are 76 tools, and all of them are in view.** reflow2 has about 200 and shows 44. Whatever of reflow2's asks
for one of the others does not work here: the list, the hints, the skills, the schema's own descriptions and every
reply were reworded so that nothing points to a tool that is not there. That is where most of the differences are.
What a reply says to do next is the same act in other words, such as "draw the link with `draw_edges`" where reflow2
names a tool for that one link, or "`create_node`" where reflow2 has a tool that sets one property.

**A reply often says a little more.** On a design with an open increment, every write says which increment is
current and whether the write touched it, and accepting something asks where it goes. A write that changes the words
of a requirement says which files and checks behind it have not answered since. A reply that shows who wrote
something says "unknown agent" where no agent was named. These are the owner's own additions. Every one is a field
beside reflow2's, or an argument that may be left out, so nothing reflow2 answers is changed by them, and most are
not there when there is nothing to say.

**Arguments and proofs are judged as reflow2 judges them.** A read says how a claim reads from the arguments for and
against it, a write says what it has just refuted, and the reports count what the reasoning still owes. Four rules
are the owner's own; the newest, of 2027-01-01, is that a lemma proved twice counts by its confirmed proof, so what
rests on it can read proven while the older proof is kept. So is a fifth thing: what a write says of a claim, a step
or a test is what the next read says of it, where in four cases reflow2's reply says something the next read denies, or leaves out what it turned
refuted.

**Some faults of reflow2 were not copied.** `delete_node` with the wrong type loses nothing here; reflow2 deletes
the record's links and says it deleted nothing. A type that does not exist is refused; reflow2 answers with an empty
list. A list of checksums or of records names every item that is wrong, not the first. `what_next` does not offer a
decision that was withdrawn. A report that could not finish says what it did not check. A file that only names its
author is found to serve nothing.

**An import keeps what it replaces and stores no hidden character.** What a record held before a file was brought in
over it is kept in the design, and the reply names the record and where, as for any other write; reflow2 keeps it
nowhere. Characters that a person does not see and a machine reads are taken out of a file's words, and the reply says
of which kinds and from where; reflow2 stores them and says so. **So one thing does not come back as it was: a design
whose stored words hold such characters is not byte for byte the same after an export and an import, and its content
hash is another.** An id that holds one is refused, since without it the id would name another record. (The owner's word
of 2026-12-23, after flo2-core was accepted.)

**A part is never read as the whole.** A link says how much of a need a function covers. Where it does not say, reflow2
reads all of it; here the need reads as not said, and not as delivered, and the person is asked once for each need: is
that all of it? A function that covers a part closes no increment either, which reflow2 reads in one report and not in the
others. What a check did not show has a place of its own, and a need that reads delivered on such a check says so. **A
design brought from reflow2 will read fewer needs delivered than it did there, until these questions are answered**: how
many is said whole, a few are listed at a time, and one call takes many answers. (The owner's word of 2026-12-23, after
flo2-core was accepted.)

**What an accepted decision has withdrawn no longer counts, in any report or check.** A withdrawn function delivers
nothing; a withdrawn need is not among those to be delivered; a withdrawn piece of a split need is not needed for
the whole; a withdrawn check does not pass, and a withdrawn file builds nothing. reflow2 leaves each out in some
reports and counts it in the others. An item withdrawn from an increment stays on its list, marked, and the
increment no longer waits for it. A need that reads as it does for a withdrawal says so. A need marked `dropped`
reads the same way, and a report that says why says `dropped`; marked back to another status, it counts again. The
same holds where a report is about something else: what is withdrawn or dropped is in no list and no total, adds
nothing to a budget, breaks nothing, and governs, answers and asks for nothing. So **a function whose every need was
withdrawn or dropped reads as one nothing asks for**, and **a function whose only component was withdrawn reads as one
no component provides**. It holds for a record of any type: a component, an interface, an increment, a finding, a
release. A withdrawn acknowledgement no longer silences its finding, and a second one is refused, with the decision to
take back first. (The owner's word of 2026-12-23, after flo2-core was accepted.)

**`loop_status` looks at the design alone.** It does not measure files on disk, nor say whether a saved copy is
behind, and no copy is kept beside the store. Since 2026-12-27, behind a trusted gateway, it also says what the other
designs the caller may read say of this one. `reconcile_artifacts` is told what was seen; reflow2, holding the
folder, looks itself.

**On a person's own machine, sessions share a design through a program of their own account**, for as long as one is
open, and not through a port anyone on the machine can reach. The plugin lists every tool in a folder with no
design, and the first write makes one.

**Hosted, only the gateway says who is calling.** A design another one pins is read where the same server holds it,
and nothing is fetched over the network or opened by a path. A read over a hub ends at its 25 seconds and says which
designs it did not come to; reflow2 waits for the one it is on.

**20 skills are served of reflow2's 36**, each in a text the owner agreed to: the last four, on arguments and proofs,
on 2026-12-25. No text, description or reply names a skill that is
not served. What was changed in each is set out in [the skill text changes](skill-text-changes.md), sections 5 to 12.
The skill that starts a design asks two questions reflow2's does not: what worries the person, and whether missing a
need would sink the project. The second is asked in reflow2 by a skill that is not served here.

**It calls itself flo2-core.** Until it was accepted its texts still said reflow2, as they were carried. Since
2026-12-23 each says flo2-core where it means the program the reader is talking to, and reflow2 only where it means
reflow2.

## What was compared, and what was found

reflow2 0.105.0's answers to 9,694 calls are kept in the repository: every one of the 76 tools, on made-up designs,
and among them the calls reflow2's own server tests make. On every change they are made again on the program, over
its input and output, and hosted over HTTP behind a stand-in for the gateway, where reflow2 was asked again hosted
too ([the checks](checks.md), section 6). Each answer must be reflow2's, but for what is on this list.

Of reflow2's 1,600 server tests, 1,063 call a tool that is kept. Each is
[listed](../crates/host/tests/reflow2-0.105.0/server-tests.tsv) with what holds it: 762 are held here, 299 ask
something this list or another document names as different, and two assert nothing a client sees.

**Four differences were found that no document had named, and the owner settled each on 2026-12-23.** In two flo2-core
now answers as reflow2 does: a tool asked for by a name that is not served, such as `update_requirement`, is refused
with what the guess was near; and a file asked of `export_graph` on a program started for reading only is refused
with reflow2's code. In two its own answer stays, and is on the list below: the note that new words read like records
already there names every one of them, and a hosted import with a status that is none is refused for the status.

## The full list

The words in quotation marks are how the row of interface 10, section 8, opens, where more is said.

### Its name

| Here | Why | Row of section 8 |
|---|---|---|
| Where a text means the program the reader is talking to, it says flo2-core. A sentence about reflow2 itself, a file or a design of either program's, and every name another program reads keep reflow2's name. | The owner's word of 2026-12-22, done once flo2-core was accepted. | "Where a text calls the program" |

### Which tools there are

| Here | Why | Row of section 8 |
|---|---|---|
| 76 tools, every one listed. reflow2 serves about 200, lists 44 and reaches the rest through one tool that calls another by name. | The 76 are the ones that are used. The tools left out were chosen by the owner. | "About 200 tools are" |
| The tool list is the same for every design. reflow2 adds a design's recorded lessons to the descriptions in the list; here `get_skill`, and `describe_schema` asked about one tool, give them. | A list made once is not made again, from the design, each time a client asks. | "The tool list is" |
| `describe_schema` asked about one tool says the lessons are given there, and does not say they are in the tool list. | They are not in the list (the line above). | "`describe_schema` asked about one" |
| `find_tools` searches the 76, so its count is 76 and for 30 of the 297 questions reflow2's own tests ask, another tool comes first than reflow2 put first among the 76. | A word is rarer or commoner among 76 descriptions than among 200. | "`find_tools` weighs a question's" |
| A list of the tools that write a record type or draw a link names only tools that are served. | A pointer to a tool that is not there sends an agent to a call that fails. | "Every tool reflow2 serves" |
| A name nothing serves is refused with what it was near, as in reflow2: the tool that makes a record type it names, how a record is changed, and the nearest names, which are of the 76. | Only a tool that is there is named. | "A name nothing serves" |

### What a reply holds beside reflow2's fields

| Here | Why | Row of section 8 |
|---|---|---|
| Every tool that writes takes `working_on`, and its reply holds `increment`: which open increment is current and whether the write touched it. | The owner's accepted requirement. Absent when no increment is open. | "No tool takes an" |
| `add_change_event` also names each open increment the change touches, or says it is in none. | The same. | "`add_change_event`'s reply says what" |
| A number is worked out in the call that saves it: `add_constraint` takes a `calculation` and `add_decision` takes `calculations`, a formula over named inputs. The calculation is kept, and is worked out again in the same write when a quantity it took changes. | The owner's word of 2026-12-30. A number typed in from elsewhere does not move with what it came from. | "A number is worked out somewhere else" |
| A part's contribution to a budget may name a quantity as its `source` and give no number: it is that quantity's number, in the budget's unit, and moves with it. | The owner's accepted requirement that a budget is added up across the parts. | "A contribution to a budget" |
| A check whose last run failed passes for nothing in any report, whatever its status says, until a run passes. What is then no longer shown to work is named, and what is only claimed is counted. | The owner's word on what a failed check takes back (2026-12-31). | "A check whose status says `passing` counts as passing" |
| A belief about the world is a finding of the type `belief`. The write that ends it names everything that rested on it, and `loop_status` is not clean while something still does. | The owner's word on how a belief is kept (2026-12-31). | "Something believed true of the world is a dated fact" |
| What may go wrong is a record of its own, `Risk`, in a second version of the schema. A design made before it holds none until its owner says it may. A write that says a risk happened names what it threatened, and `loop_status` asks about the open ones. | The owner's word on how a design comes to hold risks (2026-12-31). | "The schema has 28 record types in one version" |
| An export says which version of the schema its design is written under, and not which is the program's newest. | The same. | "An export's stamp says the program's version" |
| `add_requirement` takes why a need exists (`rationale`), and `loop_status` counts the accepted requirements that do not say who asked, why, how they are checked or which need they lead up to. Nothing is refused. | Two accepted requirements from the systems engineering template (2026-12-17), and the owner's word on how it is asked (2026-12-31). | "A requirement keeps its reason in no argument" |
| A number with a unit that a decision states is named, by the write and by `loop_status`, until a record joined to the decision gives it or a person said that it needs no origin. It is never refused. | The owner's accepted requirement that a decision that states a number says where the number came from (2026-12-31). | "A number a decision states is text like any other" |
| The records a record's own text names by exact id, and the pinned design whose pull request it names, where no link joins the two, are shown as linked, from the text and not confirmed: by the write, on a record read with its links, and by `loop_status`. Nothing is stored for it, and no other report reads it. | The owner's word that flo2-core makes these links itself and works them out from the text (2026-12-31). | "An id in a record's text is text like any other" |
| A write that settles a decision says what rests directly on it, and is refused where that is five or more built things and other decisions until the person was asked what undoing it would cost. | Two needs the owner accepted from reflow2's design (2026-12-27), and the owner's word on where the question begins (2026-12-31). | "A decision is accepted without a word of what already rests on it" |
| `add_change_event` takes `finishes`, the steps of an increment the change finishes. Its reply says of each whether it reads done and what is missing, and asks about a step the change touches and does not name. The write that leaves an increment with nothing open asks whether the owner closes it. | The owner's word of 2026-12-28. No step is marked by hand. | "`add_change_event` says what a change" |
| The reply of a write that puts planned work before other planned work says what that work needs first, in an order it can be done in, what can start now, the longest chain, which increments are pushed back, and for how much of it no need is recorded. | The owner's word of 2026-12-28. It informs, and no write is refused for it. | "A write that puts planned work before" |
| A write that says another increment in `working_on` is refused while every step of the one the session leaves is done and it is neither marked arrived nor waiting for a person's answer. | The owner's word of 2026-12-28. No other write is refused for an increment. | "A session goes from one increment" |
| A scheduled check reads delivered when it passes, a scheduled decision when it is accepted, and an idea when what it became for the same moment is delivered. | The owner's word of 2026-12-17: what is scheduled counts when it is done, whatever its type. | "A check or a decision scheduled" |
| Every tool that writes takes `as_read`, the marks `get_node` and `scan_nodes` give of the records it rests on, and is refused when one has changed since. Its reply holds `records_written`: each record it wrote, its mark, and when it had last changed before. | The owner's word of 2026-12-28. Several sessions work on one plan. | "`create_node` alone can be told" |
| A write that leaves a function built with no requirement behind it says so. | The owner's choice of 2026-12-16. The write is never refused. | "`set_capability_status`, `add_capability` and the" |
| A write that leaves a function no module delivers says so, in `with_no_module`. | The same. | "`add_capability` and the generic" |
| A write that makes a requirement, a decision or a function another design of the hub already holds names that design and the record, in `held_elsewhere`. The write is never refused. | The owner's word of 2026-12-27: in a hub a thing is written once, in the design it is about. | "A write's reply says nothing of the hub" |
| A write that makes a requirement, a decision or a finding that names one design below and no other says so, in `may_belong_lower`, and `loop_status` asks about such requirements until a person answers. Nothing moves by itself. | The owner's accepted requirement of 2026-12-27, and their choice for decisions and findings. | "A write's reply never says" |
| `plan_epoch` takes `steps`, the records an increment is to deliver, and its reply holds `plan`. | So an increment cannot be planned as a list in prose. | "`plan_epoch` takes an epoch's" |
| `propagate_from` names the open increments a change reaches, in `increments_reached`. | The owner's accepted requirement. | "`propagate_from`'s reply says what" |
| `what_next` lists first what is next in the current increment, in `current_increment`. | The owner's accepted requirement. The ranking of decisions below it is reflow2's. | "`what_next` ranks the open" |
| The four tools that accept a requirement or a decision take `scheduled_for`, and a write that accepts one scheduled for nothing asks where it goes. | The owner's accepted requirement. | "`set_requirement_status`, `add_requirement`, `set_decision_status` and" |
| `loop_status` and `graph_report` count what is accepted and scheduled for nothing. | The net behind that question. | "`loop_status` lists the open" |
| A write that changes the words of a requirement, an accepted decision or an interface names the files and checks behind it that have not answered since, in `left_unanswered`. | The owner's increment "a change leaves something owed". | "A write's reply says nothing of the files" |
| `detect_gaps` and `loop_status` count what stands unanswered over the whole design, and `export_graph` says when a file leaves that out. While anything does, `loop_status`'s `clean` is false. | The same. | "`detect_gaps`, `loop_status` and `export_graph`" |
| `acknowledge_gaps` given one of those ids records the answer in words and says so, in `recorded_answers`. | The same. | "`acknowledge_gaps` records each acknowledgement" |
| `loop_status` says when the files or the test results have not been fed back for more than ten changes, in `carriers_overdue`, and its `clean` is then false. | The same. | "`loop_status` says nothing of when" |
| `loop_status` says whether the file a design was last exported to is behind it, in `exported_file`, and its `clean` is then false. | People who share a design by a committed file were not told (reported from use, 2026-12-29). | "`loop_status` says how the design stands" |
| Two times more are kept beside each record: when its words last changed and when it last answered. | They are what the four lines above are read from. | "A record keeps two" |
| `export_graph` takes `words_and_answer_stamps`, which carries those two times in the file. | Off unless asked, since reflow2 does not know the two names. | "`export_graph` with `stamps` writes" |
| A write of a property under one of those two names is refused. | A caller could otherwise mark its own work as answered. | "A write that sets" |
| `get_node` and `export_graph` take `last_written`, which says who each record and link was last written for and through which agent. | A reader who doubts a record can ask whom it came from. Off unless asked, since it names people. | "`get_node` and `export_graph` say nothing" |
| `export_graph` takes `format`: with `sysml` it gives the design as SysML version 2 text, with a report of what was left out. | Whoever works in that language can be handed a design. | "`export_graph` writes a design in one form" |
| `loop_status` says which other designs name this one as a part of them or as one they use, which designs of a hub nobody has given a place, and which design is a part of this one while no part here is said to be it, in `stands_to_others`; its `clean` is false while one waits. A person answers once, for all of them together. | The owner's accepted requirement, that a design in a hub says what it is a part of (2026-12-27). | "`loop_status` says nothing of which" |
| `detect_gaps` and `loop_status` ask about a part that is given many functions and holds no parts of its own, in `one_box`: is one box what the person wants, or are new parts and interfaces to be defined. The answer that one box is right is kept and not asked again. | The owner's accepted requirement, that the agent asks about one black box that is given many functions (2026-12-25). | "A design where one part is given" |
| `detect_gaps`, `loop_status` and `graph_report` say which of the gap checks looked and, of the others, what they need that the design does not hold, in `looked`. | A check that did not look is never read as one that found none: the knowledge graph template's rule, and the owner's choice of 2026-12-17. | "A check that finds nothing because" |
| `propagate_from` and `unclaimed_findings` say what the caller named and nothing could be read from, a record nothing is linked to or a change that names nothing it changed, in `did_not_look`. | A reach of none is never read as a change that affects nothing when nobody could look: the same rule and choice. | "A reach of none from a record" |
| `detect_gaps` and `loop_status` ask about a function whose work sits in parts other than the one it is given to, in `work_elsewhere`, and count those of which it cannot be told. The answer that it is meant is kept for that part. | The owner's accepted requirement, that such a function is found and asked about as a sign of drift (2026-12-25). | "No reply says that what carries a function out" |
| `propagate_from` hands over, in `works_within`, the part each function a change starts from is given to, what that part may use, and the specs of its interfaces. | The owner's accepted requirement, that before work on a function the agent is handed its part and that part's interfaces (2026-12-25). | "`propagate_from` says what a change reaches, and" |
| `loop_status` does not ask how a pinned design stands to this one when another design already says it is a part of it or when it has no place at all, and asks the same question of several pins in one line. | The question is answered there, and one question is asked once. | "`loop_status`' `members_unlinked` names every" |
| `loop_status` says what is open now, in `open_now`: the increment being worked on, what is broken, what may be fixed and nobody said so, whom it waits for, and what has not moved for four weeks; on a hub itself, for each of its designs. | One question about a hub that is used to run something answers what is open in all of it (the owner's word of 2026-12-28). | "`loop_status` says what the loop owes" |
| `loop_status` on a hub on a person's own machine says which two of its designs the records tie together, by how many records and by which pull requests, and where neither design says so, in `designs_tied`. It is worked out each time, and what is read from a text is marked as not confirmed. | Nobody has to say that two projects belong together when the recorded work says it (the owner's word of 2026-12-31). | "`loop_status` does not say which designs of a hub" |
| `graph_report` takes `page`, which writes one page file that shows a design and those it pins to somebody who does not run the program. What is decided, required or ruled is on it only where the person asked for it. | The owner's words of 2026-12-27 and 2026-12-28. | "`graph_report` answers whoever calls it" |
| `reconcile_artifacts` takes `source`, which keeps the version of its source a design describes and, handed what changed since, names the records behind those files and the files no record knows. | The owner's choice of 2026-12-27. | "`reconcile_artifacts` compares the registered files" |
| Where a reply shows who wrote something and no agent was named, it says "unknown agent", in `who_acted`. | A blank is not to be read as a person. | "A reply that shows" |
| Each move of a record's status is kept on the record, in `status_moves`: the status before and after, the day it was written, the day it took effect where that was said, the person and the agent, or "unknown". | The owner's choice of 2026-12-17 and word of 2027-01-01. Who moved a status, and when, could not be read back. | "A record holds the status it has" |
| The text a session opens with says never to write what a licensed professional must sign, and to record what it must meet and who signs it. | The owner's requirement, agreed by the owner on 2026-12-23. | "The opening text says" |
| A finding of a defect says in `root_cause` whether its cause was looked for: not yet, which is kept and owed in `loop_status`, or yes, with three candidates at least, each with the measurement that could have ruled it out and what came back. Without it the finding is refused. | The owner's word of 2026-12-28. Asked for in words alone, the steps were skipped. | "A finding of a defect may" |
| A finding that is no defect and says what the cause of something is, is written, and the reply asks in `cause_stated` whether that cause was looked for. | The owner's yes of 2026-12-30: such findings passed unasked, and a cause nobody looked for reads as a fact. | "A finding that is no defect may" |
| `add_verification` and `set_verification_status` take `does_not_show`, what the check did not show, and a requirement that reads delivered on it says so. A later run that says nothing of it leaves it standing, and the reply says so. | The owner's word of 2026-12-23. | "What a check did" |
| `snapshot_before_change` takes `rationale`, why the change is made, as `add_change_event` does. Left out, nothing is written for it. | The owner's word of 2026-12-23. | "`snapshot_before_change` records what" |

### What reflow2 does for a line of reasoning, and flo2-core does not yet

| Here | Why | Row of section 8 |
|---|---|---|
| In the texts about a line of reasoning, the refusals of `add_inference` among them, a run of spaces that reflow2's replies carry is one space, and the program is called flo2-core. | A run of spaces is a slip of reflow2's source. | "Some texts about a line" |
| `reasoning_report` reads a whole argument back as reflow2's does, and does not take `map`, which gives a proof search as one page. | The owner's word of 2026-12-24: the map of a proof search is not carried. | "`reasoning_report` takes `map`" |
| `record_finding` refuses a round of a proof search. | A round recorded without its reading would be wrong if the map were added later. | "`record_finding` takes a round" |

### Five rules of the owner's for a line of reasoning

| Here | Why | Row of section 8 |
|---|---|---|
| A requirement that a step rests on as delivered reads by flo2-core's own rule of delivery: one delivered in part, or whose links do not say how much they cover, is not delivered, and the step waits on it. | The owner's word of 2026-12-23, that a part is never read as the whole. | "A step that rests on a requirement" |
| What an accepted decision has withdrawn counts nowhere in a line of reasoning: a withdrawn step concludes nothing, and a withdrawn objection, reply or ruling is not listed. A premise that was withdrawn still fails the step that rests on it, as in reflow2. | The owner's word of 2026-12-23. In reflow2 the step reads as one that fails, and the objection as answered. | "A step an accepted decision" |
| A claim more than 64 steps above its ground always reads unknown, whatever was asked first. In reflow2 it holds when a claim nearer the ground was read before it, so the same question can have two answers. | The owner's word of 2026-12-24. | "A claim more than 64 steps" |
| A claim that rests on a lemma with two proofs reads proven when one of its own steps is confirmed and everything that step rests on is proven the same way: a lemma counts by its confirmed proof, and the older proof nobody confirmed is kept and still counted. In reflow2 every step beneath must be confirmed, so the claim reads shown until the older proof is removed. A confirmed proof that holds only under a bridge, a citation nobody checked or an assumption does not make a proof beside an unconfirmed one that holds outright. | The owner's word of 2027-01-01. | "A claim that rests on a lemma with two proofs" |
| `loop_status` counts what a proof owes as `reasoning_report` and `get_node` read it. A premise that says a formal statement models a claim of another field (a bridge) is counted under a name of its own and not as a premise that cites no source, and a claim counts as shown but not proven only when its own record reads shown. In reflow2 a bridge with no source is among the uncited premises there, and is listed apart by `reasoning_report`. | The owner's word of 2027-01-02. | "`loop_status`' `reasoning` counts what a proof owes" |

### What a write says is what the next read says

| Here | Why | Row of section 8 |
|---|---|---|
| `add_verification` with a statistical test says what the test reads once the whole call is done. reflow2 works it out before a null in the same call takes a field away, so it can say "supported" where the next read says unknown. | The owner's word of 2026-12-25: a write's reply matches the next read. | "`add_verification` with a statistical test and" |
| A statistical test whose level an accepted decision has withdrawn is told that the level is withdrawn and that the test spends nothing of it. The link is still drawn. reflow2 says the test has spent it. | The same, and the owner's word of 2026-12-23 that what is withdrawn counts nowhere. | "A statistical test whose record names" |
| A write that is the first to rest a claim on a record of another design says what that record reads there. reflow2 says it was not reached, and reads it in the next call. | The same. | "A write that is the first" |
| Every write names the claims it turned refuted, however far they lie from what it changed. In reflow2 seven writes do, each only of what it objects to itself. | The same, and the owner's word that every write says what it refutes. | "`add_inference` does not say" |

### Where reflow2 loses or misstates something, and flo2-core does not

| Here | Why | Row of section 8 |
|---|---|---|
| A function marked `planned`, with no file and no passing check of its own, is not counted as built because the part it belongs to is. The person is asked whether it is built. In reflow2 it reads built and checked, and a need resting on it reads delivered. | The owner's word of 2026-12-28: a plan is not to be reported as a thing that is there. | "A function marked `planned` reads built" |
| A requirement handed straight to a part, with no function named, is asked about: which function of that part meets it. In reflow2 any link that satisfies a requirement ends its question, so nothing asks. | The owner's accepted requirement of 2026-12-26, built 2027-01-01. | "The finding that nothing satisfies a requirement is silent" |
| `record_finding` with a cause that is not there says nothing was written. reflow2 says the finding was written, and it was not. | A refusal must say what is true of the design. | "`record_finding` with a cause" |
| A null sent to `create_nodes` unsets the property, as it does in `create_node`. reflow2 stores the null. | One meaning for one thing. | "`create_node` reads a null" |
| The refusal of a list of records names what was wrong when an approver is not there. | reflow2's heading gives another reason. | "`create_nodes`' refusal of items" |
| `delete_node` given the wrong type deletes nothing. reflow2 answers `deleted: false` and has deleted the record's links. | A silent loss. | "`delete_node` given a type" |
| `delete_edge` and `delete_node` given a type that does not exist refuse it. reflow2 answers `deleted: false`. | "No such link" and "no such type" are different facts. | "`delete_edge` given a link" |
| `scan_nodes` given a type that does not exist refuses it. reflow2 answers an empty list. | The same; and reflow2's own description says it is refused. | "`scan_nodes` asked for a" |
| `loop_status` says of a requirement that a step of reasoning delivers that the step concludes it, and how its premises stand. reflow2 says the requirement is satisfied by the step, "realized with a passing check". | A step is neither realized nor checked. | "`awaiting_word` says of a requirement" |
| `what_next` never ranks a decision that another has withdrawn. | Every other report already leaves them out. | "`what_next` reads every decision" |
| `graph_report` answers what it could work out and names each check that did not run. reflow2 fails the whole call. | A shorter list must never read as a quieter design. | "`graph_report` fails the whole" |
| `detect_gaps` does the same. | The same. | "`detect_gaps` fails the whole" |
| `detect_gaps` asks where the agent's instructions live once five files of code, tests or configuration are registered. reflow2 asks after five files of any kind, a ring's or a story's too. | A tool for designing anything. The owner's word of 2026-12-29. | "`agent_instructions_unregistered` is raised" |
| `graph_report`'s measure of how parts are grouped is the same on every call. reflow2's moves in its last digit. | The parts are added in one fixed order. | "`graph_report`'s `allocation.modularity` differs in" |
| The note that new words read like records already there names every one of them. reflow2 leaves out some once its index holds old copies of records. | The owner's word of 2026-12-23. | "The note that new" |
| A link that does not say how much of a requirement it covers is not read as all of it, in any report: the requirement reads as not said, is asked about once, and is counted apart. A write that draws such a link says so and is not refused, and `add_capability` takes `coverage`. | The owner's word of 2026-12-23. Where every link says how much it covers, nothing differs. | "A SATISFIES link that" |
| A function that an accepted decision has withdrawn delivers no requirement and satisfies none, in any report, and the reports say so where that is why a requirement does not read delivered. | The owner's word of 2026-12-23. In reflow2 one report leaves it out and the others count it. | "A function an accepted" |
| A requirement, a piece of a split, a check, a file or an item of an increment that an accepted decision has withdrawn counts in no report and no check, and the reports say so where that is why something reads as it does. | The owner's word of 2026-12-23. In reflow2 some reports leave each out and the others count it. | "Whatever else an accepted" |
| A requirement marked `dropped` reads in every report and check as one an accepted decision has withdrawn, and a report that says why says `dropped`. | The owner's word of 2026-12-23. In reflow2 some reports leave it out and the others count it. | "A requirement whose `status` reads `dropped`" |
| What is withdrawn or dropped counts for nothing where a report is about something else than delivery either: in no list, count, budget, breach or defect, and as nothing that governs, answers or asks for another record. | The owner's word of 2026-12-23. In reflow2 a list can name more than its own total, a withdrawn ruling still parks, and a withdrawn part still adds to a budget. | "What is withdrawn, and" |
| A budget is added up and held against its limit as the decimals that were written: parts of 0.1 and 0.2 meet a limit of 0.3. reflow2 reads them as over it. | The owner's word of 2026-12-31. | "The parts of a budget are added" |
| An answer to one question about a part does not end the question how parts of its kind are recorded (`encoding_undecided`). In reflow2 an answer to any question about the part ends it. | The owner's word of 2027-01-01. | "An answer to any question about a part" |
| A record of any other type that an accepted decision has withdrawn counts in no report and no check: a component, an interface, a flow, a release, an environment, an increment, a finding, a divergence, a reading, a step of reasoning, a contributor. A function whose only component was withdrawn reads as one no component provides. | The owner's word of 2026-12-23. In reflow2 each still counts, a withdrawn increment is still open, and a withdrawn deferral still sets its subject aside. | "Whatever other type an" |
| An acknowledgement that was withdrawn no longer silences its finding, and a second acknowledgement of the finding is refused until the withdrawal is taken back. | The owner's word of 2026-12-23. In reflow2 the finding stays silenced, and the second is written over the first. | "An acknowledgement that an" |
| A release leaves out a file or component that an accepted decision has withdrawn, and names it. Nothing is scheduled for a withdrawn increment or release: the call is refused, with who withdrew it. `governed_by` does not call a withdrawn ruling in force. | The owner's word of 2026-12-25. In reflow2 a release ships what was withdrawn, work can be scheduled where no report counts it, and the ruling is said to be in force while no check reads it. | "A write takes what" |
| An increment's reading of what is delivered, and every other one, takes a function that covers a part, or is only promised, as `graph_report` does: it does not deliver the requirement. | The owner's word of 2026-12-23. In reflow2 one report says so and the others do not. | "`arrival_delta`, the open increments" |
| A file whose only link is to its author is found to serve nothing. reflow2 counts that link as one that says what the file is for. | The owner's word of 2026-12-23. Records of other types are read as in reflow2. | "A file is found" |
| An import keeps what it replaces, in a snapshot as every other write does, and names the records in `prior_state_preserved`. reflow2 keeps the earlier words nowhere. | The owner's word of 2026-12-23. | "An import over a" |
| An import takes hidden characters out and says of which kinds and from which fields; an id that holds one is refused. reflow2 stores the file as given. A design whose words hold such characters does not come back byte for byte. | The owner's word of 2026-12-23. | "An import stores its" |
| No description says that the server measures a file, or reads a setting for `loop_status`' time. | flo2-core does neither. | "The words of `link_artifact`" |
| A hosted import that names nobody, with a status there is not, is refused for the status, with the list of statuses. reflow2 says nobody is named to sign. | The owner's word of 2026-12-23: it says what to put right. | "A hosted import that" |
| When a requirement is split with the names `child_id` and `parent_id`, the child is the piece. reflow2 has the two the wrong way round, and records the whole as a piece of its piece. | The owner's word of 2026-12-23. | "A `decomposes` item of" |
| A `contains` item with a part as the holder puts the other part inside it, as `contain_component` does, and `add_component` names that item for nesting a part. reflow2 answers that there is no Project of that id. | Asked for by the owner on 2026-12-27, after a chat could not put four parts inside a part. | "`add_component` says to nest" |
| `add_change_event` takes a commit id of up to 64 characters, so a full id of a SHA-256 repository is recorded. reflow2 takes up to 40 and refuses it. | The owner's word of 2026-12-26. Every id reflow2 takes is taken. | "`add_change_event` takes a commit" |

### What a reply says to do next, where reflow2 names a tool or a skill that is not here

| Here | Why | Row of section 8 |
|---|---|---|
| No description, hint or skill text names a tool that is not served. This is the rule; the lines below are where it shows in a reply. | A hint to call a tool that does not exist is a fault. | "Descriptions, hints and skill" |
| A hint for a tool or skill that is not here is left out, and a hint to a skill gives the size of the text served here. | The same. | "A reply's hints, ranked" |
| The sentence beside a reply does not name `list_skills`, nor the setting that shapes replies by client. | Neither is here. | "The sentence beside every" |
| `ask_question` and `answer_question`: withdraw the old question, with no tool named; draw `answers` with `draw_edges`. | `withdraw_question` is not here. | "`ask_question` asked again under" |
| `ask_question` names `open_questions` and `loop_status` as reflow2 does. No difference is left. | It held only until the two were served. | "`ask_question`'s `loop` says `open_questions`" |
| `genesis` says to draw its links with `draw_edges` and to record a standard with `create_node`. | The tools reflow2 names are not here. | "`genesis`'s checklist says to" |
| `genesis` says not to guess at the parts, and to record those that are known already. | reflow2 says to record none yet, also to a person who knows them. | "`genesis`'s checklist says not to create" |
| `genesis` ends with `detect_gaps` as reflow2 does. No difference is left. | It held only until the tool was served. | "`genesis`'s checklist ends by" |
| A function with no part and no file: one `draw_edges` item `allocate` clears both findings. | The link is drawn as an item of `draw_edges` here, as are all those named below. | "A capability with both" |
| A list of findings cut to size does not name `design_regions`. | Not here. | "A finding list cut" |
| Parts that hold no function: the sentence on two tools that propose where functions go is left out. | Not here. | "The finding on parts that" |
| A code or a standard to meet, and numbers with no unit: draw the link with `draw_edges`. | An item of `draw_edges`. | "The findings on a code" |
| No standard recorded for drawings and models: record it with `create_node`. | `add_environment_rule` is not here. | "The finding on a design that has not said what standard" |
| A violation nobody triaged: draw the link again with `create_edge`, its status set. | `set_violation_status` is not here. | "The finding on a violation" |
| Numbers with no source, an agent's instructions, a recorded divergence: draw the link with `draw_edges`. | An item of `draw_edges`. | "The findings on numbers" |
| No statement of what done means: reflow2's words. No difference is left. | It held only until `closure_report` was served. | "The finding on a design that has not said what DONE" |
| An instruction file the design does not know: reflow2's words. No difference is left. | It held only until `reconcile_artifacts` was served. | "The finding on an" |
| Published boundaries with no published requirement: mark one with `create_node`. | The two tools reflow2 names are not here. | "The finding on published" |
| A kind of record written two ways: no pointer to the establish-taxonomy skill. | Not here. | "The finding on a kind" |
| Conventions delivered at no step: they are carried by `get_skill` and `describe_schema`, and set with `create_node`. | That is where they are given here. | "The finding on conventions" |
| A divergence in a deployment: the advice ends at the fix. | `reconcile_deployment` is not here. | "The finding on a recorded" |
| A release that records shipping nothing: `release_report` is not named. | Not here. | "The finding on a deployed" |
| Parts built and still planned: reflow2's words. No difference is left. | It held only until `add_component` was served. | "The finding on components" |
| Parts coupled with no contract: draw `provides` and `consumes` with `draw_edges`. | Items of `draw_edges`. | "The finding on parts coupled" |
| `find_tools` names the `draw_edges` items that draw a relation. | An item of `draw_edges`. | "`find_tools` names, for a relation" |
| `add_component` without a description is refused asking for `description`. | reflow2 asks for `purpose`, which the tool does not take. | "`add_component` without a description is" |
| `add_component` offers no hint. | reflow2's points to `detect_defects`, which is not here; `loop_status` counts the defects. | "`add_component`'s reply ends with" |
| `add_interface`'s hint ends before the same pointer. | The same. | "`add_interface`'s hint says the" |
| `add_interface` refusing a side that is not there says to draw it later with `draw_edges`. | An item of `draw_edges`. | "`add_interface`'s refusal of a" |
| `close_increment` on a closed increment says to reopen it with `add_epoch`. | `set_epoch_status` is not here; `add_epoch` does it. | "`close_increment`'s refusal of an increment that is" |
| `close_increment` on one that arrived says to move an item with `draw_edges`. | An item of `draw_edges`. | "`close_increment`'s refusal of an increment that arrived" |
| `close_increment` with an unknown approver says to record them as a Contributor. | `add_contributor` is not here; `create_node` records one. | "`close_increment`'s refusal of an approver" |
| A part outside the tree: contain it with `draw_edges`. | An item of `draw_edges`. | "The findings on a part" |
| A decision with alternatives: settle it with `set_decision_status` and draw which one won with `review_relations`. | The two tools reflow2 names are not here. | "The finding on a decision" |
| Ideas linked to nothing: work them with `review_relations`. | The skill reflow2 names is not here. | "The finding on intent" |
| A breached parameter gives what its budget reads, and does not name `budget_report`. | Not here. | "The finding on a breached" |
| Fixes and defects not joined: draw INVALIDATES with `draw_edges`. | An item of `draw_edges`. | "The findings on a fix" |
| A violation to be fixed: write its link again with `create_edge`, with every property it has. | `set_violation_status` is not here. | "The finding on a rule" |
| Settled decisions still named as questions: reflow2's words. No difference is left. | It held only until `what_next` was served. | "The finding on settled" |
| `arrival_delta` on a check that passes with no file: say it is a model with `create_node`. | `set_capability_delivery` is not here. | "`arrival_delta`'s note on outstanding" |
| `closure_report` on a budget with no chain: draw `depends_on` with `draw_edges`. | An item of `draw_edges`. | "`closure_report`'s reason a budget" |
| Prohibitions written only in prose: join a Constraint to what it binds with `draw_edges`. | An item of `draw_edges`. | "The finding on prohibitions" |
| Needs met only inside, and contracts nobody checks or publishes: set the property with `create_node`. | The two tools reflow2 names are not here. | "The findings on a need" |
| How to park a finding: the record is then no longer listed as open. Since the words are part of what a question's id is made from, such a question's id is not reflow2's. | reflow2 names a field of a tool that is not here. | "The sentence on how" |
| `acknowledge_gaps` with an unknown approver says to record them as a Contributor. | `add_contributor` is not here. | "`acknowledge_gaps`' refusal of an" |
| `propagate_from` on a part nobody asked for: draw `require_resource` with `draw_edges`. | An item of `draw_edges`. | "`propagate_from` carried on from" |
| The note that no near-match check ran does not end by naming `relation_candidates`. | Not here. | "The note on the" |
| `draw_edges` refusing an item says to send the item again, not to call the tool. | Most of its links are not tools of their own here. | "`draw_edges` runs 30 typed" |
| `mint_seat` does not name `claim_report`. | Not here. | "`mint_seat` says a minted" |
| `claim_region` with an unknown contributor says to record them first. | `add_contributor` is not here. | "`claim_region`'s refusal of a" |
| What a reply says of a replaced record, and of a type that cannot say what it replaces, names no skill; the second says what to draw instead. | The skill it named is not served. | "`replaces`, saying what still" |
| Three of the schema's descriptions that `describe_schema` gives name no skill. | The same. | "`describe_schema` gives the schema's own descriptions, of which three" |
| The schema's descriptions name no tool that is not here, and promise nothing such a tool worked out: with the four above, and the one on a link that states no `coverage`, 71 of them are said otherwise, naming the kept way where there is one. What `find_tools` and a refused link quote of them says the same. | Those tools are not kept, nor what they worked out. No type, property, value or rule differs. | "`describe_schema` gives the schema's own descriptions, many of which" |

### Skills and the text a session opens with

| Here | Why | Row of section 8 |
|---|---|---|
| `get_skill` serves 20 skills of reflow2's 36, with texts edited to match the 76 tools. The refusal of another name lists the 20. | Each text was agreed by the owner before it was served. | "`get_skill` serves 36 skills" |
| A finding's `steps` may name only those skills and the 76 tools. | A lesson is given where its step is read. | "A finding's `steps` must" |
| `get_instructions` has no section on reaching reflow2 through a terminal command. | That way in is reflow2's own. | "`get_instructions` lists a section" |
| The text a new connection is given does not speak of a reminder at the end of a session, and lists the skills served here. | flo2-core installs no such reminder. | "The text a new" |
| A reply has one shape for every client. reflow2 shapes it by the client's name. | Fewer ways for one answer to look. | "The reply's text is" |

### What the reports read outside the design

| Here | Why | Row of section 8 |
|---|---|---|
| `loop_status` does not measure files on disk, nor say whether a saved copy is current, nor read other designs' files. `upstream_status` does the last. | Its checks read the design and nothing else. | "`loop_status` adds blocks that" |
| `loop_status` names flo2-core's version and says to restart the server when the program was replaced. | There is no shared server to stop. | "`loop_status`' `served_by` gives `reflow2_version`" |
| `loop_status` reads a failing check whose own result is kept as a failure that came back, and never says that no run failed without saying how many checks read failing. reflow2 does neither. | The owner's word of 2026-12-29: one reply does not say both. | "`loop_status`' `loop_closure` counts a" |
| `loop_status` gives the seat the host sent, or none. reflow2 makes one up. | flo2-core names no seat of its own there. | "`loop_status`' `session.seat` is the" |
| The time `loop_status` may take is set by the call only, not by a setting of the server. | No other report reads such a setting. | "`loop_status`' time is 20" |
| Its lines on what to do next name only tools that are here. | As in the group above. | "`loop_status`' lines in `next`" |
| `reconcile_artifacts` with nothing observed is refused. reflow2, holding the folder, measures the files itself. | A checksum comes from the caller, to start. | "`reconcile_artifacts` called with no" |
| `graph_report` does not say whether a saved copy is current. | No saved copy is kept. | "`graph_report` adds, beside the" |
| Two of its sentences that name reports not here are left out. | As in the group above. | "`graph_report`'s trajectory says, on" |
| `design_identity` gives the id and the name, and not where the id came from. | The store is the one place the id is kept. | "`design_identity` answers `graph_id`, `label`" |

### On a person's own machine

| Here | Why | Row of section 8 |
|---|---|---|
| In a folder with no design every tool is listed, a read of the design says there is none yet, how to work with one is answered, and the first write makes one. reflow2 lists two tools of its own. | No tool is needed to start one. | "In a folder with" |
| Started in its own plugin's folder, the program keeps the design in the client's project folder. | Otherwise every project would share one design. | "Started with no place" |
| Two sessions share a design through a socket only that account can open, for as long as one is open. reflow2 opens a port on the machine for two hours. | Any account on the machine could write through that port. | "Several sessions on one" |
| The text index is checked at each search, and a rebuild is reported beside the answer. | reflow2 looks only when it opens. | "The text index is" |

### Hubs, and designs that pin others

| Here | Why | Row of section 8 |
|---|---|---|
| Hosted, `upstream_status` and `external_dependency` read a pinned design held by the same server. reflow2 answers `refused`. | Saying nothing is known would be less than is known. | "**Hosted, a pinned design" |
| Hosted, a pinned design the caller may not read is `not_observed`, with why. | Nothing is read from a path or fetched there. | "Hosted, a pinned design" |
| A pin already here is declared again by its `id` alone, and no generic writer changes the hash it keeps. | reflow2 asks for the pin's whole text again and takes any hash, so an agent wrote hashes by hand. | "`external_dependency` requires `name`" |
| `external_dependency` says when it took no baseline, and why, wherever the design is watched. | A watch with no baseline is said, and not left to be found. | "`external_dependency`'s `address_baseline`, when none" |
| `upstream_status` does not offer a file as another way to watch a design in that sentence, and names no tool or skill that is not here. | As in the group on what to do next. | "`upstream_status`'s finding `not_watched` ends" |
| Hosted, a search over pinned designs says it covered this design only, and to search through a hub. | No path a pin names is opened there. | "`search_design` with `tracked_designs`, hosted" |
| On a person's own machine a pinned design's export is read, one file or a folder of files, up to 128 MiB, 500,000 files and eight folders deep, and a folder only once nothing in it has just changed. Anything past that, or a pipe or a device, is named as unreadable, with why. | A read that never ends would hold every other call, and a folder half written is some of two designs. | "On a person's own" |
| Every pinned design is read, until the call's 25 seconds are over. reflow2 reads sixteen. | A hub of more designs would have some that nobody ever looks at. | "Of the designs a design pins" |
| A pin's path is read from the design's own folder first. reflow2 reads it from the folder it was started in. | A hub is found whole from any folder, and on another machine its folder was copied to. | "A pin's path that does" |
| A search over pinned designs with wrong arguments is refused once. | Arguments are checked once for a call. | "`search_design` with `tracked_designs: true`" |
| A link into a pinned design is checked before the write begins, so of two faults another may be named first. | No other writer waits while a file is read. | "A link that names" |
| A pinned design's `loop_status` counts the caller's own calls. | A call is counted where it was made. | "A pinned design's `loop_status`" |
| A design pinned at a server is not asked for over the network: `not_observed`. | flo2-core makes no network call. | "A pinned design at" |
| A read of every design of a hub is held to one size: each design has a fair share, and says which fields it leaves out and the call that answers them. reflow2 gives each design the whole size, and the reply can be many times over it. | The owner's word of 2026-12-24: a reply that is too long is refused whole. | "A read of every design of a hub" |
| An id is whole in a shortened reply, at any length. reflow2 cuts one over 80 characters, as it cuts prose. | The owner's word of 2026-12-24: an id that is cut names no record. | "A reply shortened to its size" |
| A read through a hub has 25 seconds, and no setting of the server changes it. | As for `loop_status`. | "A read through a" |
| At the end of that time the design being read is stopped and named. reflow2 lets it finish, however long it takes. | One slow member would lose the whole answer. | "When the time of" |
| `loop_status` on a member counts the caller's calls on every design of the hub. | A call is its caller's, whichever design it ran on. | "`loop_status`' `session` on a" |
| `loop_status` counts each caller's reads and writes apart where a gateway sends several callers over one connection. reflow2 counts them all as one session's. | The owner's word of 2026-12-28. | "Where a gateway sends the calls" |
| A hint given once at the end of a batch is not repeated on each member when the caller names no seat. | One connection with no seat is one caller. | "The end-of-batch hints are" |
| Carrying a change into a hub's other designs has the same 25 seconds, and names those not reached. | reflow2 sets no limit when one design is named. | "A change's spread carried" |
| A design that cannot be opened is asked for once in such a walk. | reflow2 asks again each time it is reached. | "A design that cannot" |

### Decided in the other documents

| About | Here | Why, or what reflow2 does | Where |
|---|---|---|---|
| What is written | `link_artifact` given a new checksum for a file already linked writes it and names the one it replaced; the link keeps its completeness and conformance unless new ones are given. | reflow2 loses both. | [detailed design 6](detailed-design/06-kinds.md), section 7, 2026-12-08 |
| What is written | Accepting a checksum leaves a change recorded as `added` as it was. | reflow2 writes `modified` over it. | the same |
| What is written | A list of checksums is tried whole and every failure is named, by `set_artifact_checksums` and by `add_change_event`. | reflow2 stops at the first. | [detailed design 6](detailed-design/06-kinds.md), choice K8 |
| What is written | `add_epoch` refuses a null status, and `plan_epoch` refuses a status it would not leave on the epoch. | reflow2 ignores it. | [detailed design 6](detailed-design/06-kinds.md), section 7, 2026-12-09 |
| What is written | Writes keep every version of a record they replace, however many. | reflow2 keeps the first 64, and after that the write's reply is the only copy. | "Writes keep at most 64" |
| What is written | A snapshot past the 64 one record may have in one epoch, asked for with `snapshot_before_change`, is refused. | The number is a limit reflow2 has not. | the same |
| Search | Hits with equal scores come in the order of their ids, so a limit keeps the same ones each time. | reflow2 leaves the order to its index. | [interface 15](interfaces/15-text-search.md), "Different from reflow2" |
| Files | `export_graph` writes one file. Writing the folder form, the coordinate of the working tree and a file kept current after each write are not carried; hosted, a path is refused. | To start. | [interface 11](interfaces/11-the-import-and-export-file.md), sections 3, 7 and 8 |
| Files | `--merge-driver` asks about a record one side took out when the other drew or changed a link to it, keeps the times of a record that comes out as one side had it, and refuses exports of two designs. A conflict is finished by the same flag with `--decide`. | reflow2 leaves such a link with no end; its printed command to finish empties a file it reads. | [interface 11](interfaces/11-the-import-and-export-file.md), section 6a |
| Setting up | A repository is set up for VS Code without MCP by `--set-up vscode-terminal`, with skills in place of prompt files and one approval rule for every call; the hook at the end of a turn asks the agent to write the export. | reflow2's `init --harness vscode-cli` writes prompt files, has `read` and `write` commands, and its hook writes the export. For Claude Code, reflow2 adds its hooks to a person's own settings file; flo2-core's `--set-up claude-code` writes files the team shares, and prints the lines where a file is there already. | [detailed design 13](detailed-design/13-host.md), "Setting a repository up" |
| Files | An export carries no seal of the store that wrote it. | No kept tool reads it. | the same, section 7 |
| Files | An old design is brought up to date as it is imported, and not each time it is opened. | So opening does not read every record. | the same |
| Hosted | Only a trusted gateway says who is calling. flo2-core checks no signed token itself, lists no design to a caller who asks at a wrong address, and gives the one tool list whatever is asked. | Fewer ways to start, and nothing told to whoever asks. | [interface 12](interfaces/12-what-the-gateway-sends.md), section 8 |
| Hosted | Closing a design ends no session on it. | A session belongs to its address. | the same |
| Who acted | The acting agent is the one the call or the gateway names. reflow2 also guesses it from the client's name. | A guess is not a record. | [interface 9](interfaces/09-a-session.md), section 6 |
| A call | A write that waits longer than its time for another is answered "busy". reflow2 waits with no limit. | A caller should not hang. | [interface 10](interfaces/10-the-tools-as-a-client-sees-them.md), section 3 |
| The machine | No line about each call is written to a file beside the store, and the notice that a tool is going away is not built until one is. | Their readers are not here. | [interface 10](interfaces/10-the-tools-as-a-client-sees-them.md), section 9 |
