# flo2-core: the checks

**Status: proposed on 2026-12-02. On that day the owner settled the points section 7 lists as decided and ruled on
the nine findings of section 8 that no document answered; the rest is not agreed.** It is step 4 of the order of
work, first pass: a planned check for each requirement, before anything is built. Every check here is
**planned**, except three that need no flo2-core code and were run: the measurement of the real flo2.io designs
(section 10) and the reach of the 66 kept tools in reflow2 (section 11), on 2026-12-02, and the reading of
flo2.io's logs (section 12), on 2026-12-03. No other had been run when this was
written: no code existed then.

Later on 2026-12-03 the owner settled the split of reads and writes in the 100-at-once load and what its run
starts from (section 5), and a requirement was added (section 2, row 14). Section 7 lists these.

It is built on the requirements in the design, on the [module list](modules.md), on the last section of each of
the sixteen [interface documents](interfaces/), on [reflow2 as found](reflow2-as-found.md), and on a count of
reflow2 0.105.0's server tests taken for this document (section 6). Section 8, added later the same day, is the
first reading for the check of requirement 12.

## 1. How to read it

| Word | What it means here |
|---|---|
| Test | a program runs flo2-core and compares what comes back with what was expected |
| Inspection | something that exists is looked at and compared with a list |
| Measurement | a number is taken and compared with a limit |
| Analysis | a conclusion is reasoned from documents, with each step shown |
| Demonstration | a person or an agent uses it and it works |
| Review | a person reads the record and says whether a rule was kept |

| Level | What is checked |
|---|---|
| Unit | one module by itself |
| Integration | a boundary between modules, or between flo2-core and something outside it |
| System | the whole program |
| Acceptance | what the owner accepts flo2-core on |

Each check is recorded in the design beside what it checks. This document sets them out in one place. Where the
two disagree, the design is right and this document is out of date.

## 2. Each requirement and its check

| # | Requirement | Check | Method, level | What it shows |
|---|---|---|---|---|
| 1 | It is a new codebase built around the kept tools of reflow2 | The served tool list is exactly the tools built, each one of the 76 names (66 until 2026-12-14, when the owner added eight, and 74 until 2026-12-25): 70 from build 6, 72 from build 7, step 6 (`claim_region` and `release_claim`, 2026-12-21), and all 74 from build 8, step 2 (`external_dependency` and `upstream_status`, 2026-12-22), with `reasoning_report` the 75th (2026-12-25), no tool listed before it worked (the owner's word of 2026-12-18). Built on 2026-12-20 (build 6, step 6): `crates/host/tests/the_served_list.rs` holds the list a client is sent to the tools built, which are the 76 names in reflow2's order, reads it on a design of 1,000 records with the read counter, and holds its size in both forms, which [detailed design 11](detailed-design/11-tools.md) records | inspection, system | the list a client is given holds the tools built, each an agreed name, and no other; the size of the listing is measured at the same time |
| | | The reach of all 66 kept tools is measured again in reflow2 0.105.0, and its files are listed | analysis, system | which of reflow2's files the kept tools rest on, and how much of each. Run on 2026-12-02 (section 11) |
| 2 | Each kept tool keeps its name, arguments and behaviour | Each tool's published arguments equal reflow2 0.105.0's. Built on 2026-12-20 (build 6, step 6): `crates/tools/tests/the_served_list.rs` compares each of the 76 entries, argument by argument, with reflow2 0.105.0's own published entry, copied from its tag, and names every difference with its reason | test, acceptance | for each of the 76, the arguments a client is told about are the same as reflow2 0.105.0 publishes, apart from the differences section 8 of interface 10 names and the additions [interface 10](interfaces/10-the-tools-as-a-client-sees-them.md), section 11, names: each an optional argument that reflow2 does not take and that takes nothing of reflow2's away (since 2026-12-16, one: `steps` of `plan_epoch`) |
| | | `external_dependency` and `upstream_status` answer as reflow2 0.105.0 answered them, and `search_design` names the pinned designs it did not look in as reflow2 does. Built on 2026-12-22 (build 8, step 2): `crates/tools/tests/reflow2_pins.rs::the_two_tools_and_a_search_over_pins_answer_as_reflow2_does` | test, acceptance | on five made-up designs, 90 calls reflow2 answered, 8 of them refused, with its reading of export files, of a server and served for others, are answered alike here on the same pinned designs, their fingerprints included, but for the differences section 8 of interface 10 names, each counted; and the pins, the references and their links are stored alike |
| | | A pinned design is read only when the call may read it, and what was not looked at is never said to be unchanged. Built on 2026-12-22 (build 8, step 2): the other tests of `crates/tools/tests/reflow2_pins.rs`, and `crates/host/tests/over_http.rs::a_pinned_design_is_read_when_the_gateway_lists_it_and_said_not_to_have_been_when_it_does_not` | test, integration | one design held at a time; the two clocks a find is given; no path opened where the program serves others; a call stopped while it reads the other design writes nothing |
| | | On a person's own machine, a design that pins others by their export files answers as reflow2 0.105.0 does. Built on 2026-12-22 (build 8, step 12): `crates/host/tests/reflow2_local_pins.rs::every_call_on_a_design_that_pins_others_is_answered_as_reflow2_answers_it` | test, acceptance | on made-up designs, 214 calls of 27 tools that reflow2 answered over stdio, 41 of them refused, made again on the program itself in a folder of its own, are answered alike: every way of naming a pinned design and every kind of read of one, searches over all of them, writes aimed at one refused; an export of either program, of a later version, faulty, edited by hand, and what is no export; paths and links; links looked for as they are drawn; a file changed, gone and back; more pins than reflow2 reads; but for the differences section 8 of interface 10 names, each counted |
| | | A hub kept on a person's own machine is read whole, from any folder and after it is copied. Built on 2026-12-28: `crates/host/tests/a_hub_on_one_machine.rs` | test, system | on a made-up hub of 24 designs, files and folders, asked by the one-shot call alone from another folder, and again once copied with the first taken away: every design reads as it was when it was pinned, a search is over all, one is opened by its id; a pin by a path of the first machine says how it is written, and put right it holds its baseline |
| | | On a person's own machine a hub's loop asks for every relation nobody has stated, all of them together. Built on 2026-12-28: `crates/host/tests/a_hub_on_one_machine.rs::a_hub_says_who_has_no_place_and_which_part_a_design_is_until_it_is_answered` | test, system | on a hub of four members asked by the one-shot call alone, one with no place, one that is a part's own design, one with no export, one that is no design: the first is owed, the tie of the second is asked for, the third is named as not read, nothing is asked of the fourth; answered, neither is asked again |
| | | An export file is read again when it has changed and not before, within a bound, and never written to; hosted, none is opened. Built on 2026-12-22 (build 8, step 12): the tests of `crates/host/src/exports.rs`, the other tests of `crates/host/tests/reflow2_local_pins.rs`, and `crates/host/tests/over_http.rs::hosted_no_path_a_pin_names_is_ever_opened` | test, integration | reads and imports are counted; a file replaced with the length and the time it had is noticed; a pipe is not waited on, and each wait of these tests has a limit; what does not fit is made for its call and let go; the file, and the folder it is in, hold what they held; hosted, with a pin that names a readable file, nothing of the file is in any reply |
| | | A design pinned by a folder of one file for each record and link answers as reflow2 0.105.0 does, and has the fingerprint of the same design in one file. Built on 2026-12-22 (build 8, step 12): `crates/host/tests/reflow2_local_pins.rs::a_design_pinned_by_a_folder_of_one_file_for_each_record_is_answered_as_reflow2_answers_it`, and the tests of `crates/exchange/src/layout.rs` | test, acceptance | on made-up designs that reflow2's own export saved both ways, 282 calls it answered over stdio are answered alike: the same 37 calls on the file and on the folder; the baselines reflow2 took of the folders hold; each of 43 states of a folder, among them files edited by hand, misplaced, held twice, cut short, in conflict, unknown, hidden, linked, and changed between two calls; but for the differences section 8 of interface 10 names, each counted |
| | | Such a folder is read again when any file in it has changed and not before, is never read as some of two designs, and is read within bounds. Built on 2026-12-22 (build 8, step 12): the tests of `crates/host/src/exports.rs` whose names say a folder, and `crates/hub/src/finder.rs` | test, integration | reads are counted; a file written in place with the length and the time it had, one replaced, added or taken away are each noticed, and a file beside the design is not; while a second design is written over the first, every ask gives one of the two; one that never rests ends the ask; too many files, too many bytes, folders too deep, a link back to its own folder and a pipe each end the ask, which says which; a stopped call reads no more |
| | | A call on a hub's address answers as reflow2 0.105.0 answers it: aimed at one member, or run on every design the caller may read. Built on 2026-12-22 (build 8, step 3): `crates/host/tests/reflow2_hub.rs::every_call_on_a_hub_is_answered_as_reflow2_answers_it` | test, acceptance | on five made-up designs, 157 calls of 27 tools that reflow2 answered over HTTP behind a stand-in for the gateway, 47 of them refused, are answered alike: every way of aiming a call, reads of every design, searches in one list, replies held to a size, writes, an import into a member, a member not readable, one not served, no time left, and no hub served; but for the differences section 8 of interface 10 names, each counted; and each design holds the same records and links afterwards |
| | | A call through a hub holds one member at a time, under one clock, and names each design it did not reach with why. Built on 2026-12-22 (build 8, step 3): the other tests of `crates/host/tests/reflow2_hub.rs`, the unit tests of `hub`'s `aim.rs`, `clock.rs` and `together.rs`, the shared `graph`'s `tests/graph_own.rs::a_stop_signal_with_a_time_stops_a_stream_once_it_has_passed_and_says_whether_it_did`, and `crates/host/tests/over_http.rs::a_call_on_a_hub_is_aimed_and_a_read_runs_on_each_member_the_call_may_read` | test, integration | each of stages 1 to 3 walks the arguments once whichever designs a call runs on; a read the end of the clock stops is named as not reached and never read as empty; a member that cannot be opened now is named with why; over HTTP, with room for two open designs, a hub's three members are read, and one not listed as readable is not |
| | | A change's spread is carried into a hub's other designs as reflow2 0.105.0 carries it. Built on 2026-12-22 (build 8, step 4): `crates/host/tests/reflow2_hub_walk.rs::a_change_through_a_hub_reaches_what_it_reaches_in_reflow2` | test, acceptance | on nine made-up designs, 72 calls of `propagate_from` that reflow2 answered, 6 of them refused, are answered alike: two designs in a row, a circle, a design that refers only to one come to later, pins of both kinds, a member not readable and one not served, a recorded change, `arriving_from` and `interfaces`, a change that reaches nothing, replies held to a size, and no hub served; but for the differences section 8 of interface 10 names, each counted |
| | | A claim that rests on a record of another design comes to what it comes to in reflow2 0.105.0, and says why where that design may not or cannot be read. Built on 2026-12-25: `crates/host/tests/reflow2_premises_elsewhere.rs::a_claim_on_another_designs_record_comes_to_what_it_comes_to_in_reflow2` and `::over_the_protocol_it_comes_to_the_same` | test, acceptance | on five made-up designs, 161 calls that reflow2 answered are answered alike, each reply whole: a record that holds there, fails, is contested, gone, withdrawn, conditional or evidence alone; one in a design the caller may not read, one that is not served, and two designs that rest on each other; the reports, walks and writes that read them; callers who may read more or less; no gateway, and a person's own machine. Two differ, in what is marked dropped, which counts nowhere here |
| | | What was read of another design goes with the call, tells a caller nothing of a design they may not read, and is asked for only where a claim rests on it. Built on 2026-12-25: the other tests of `crates/host/tests/reflow2_premises_elsewhere.rs`, `crates/checks/src/reasoning/tests/far.rs` and `who_asks.rs`, and the shared `graph`'s `tests/graph_own.rs::what_is_put_beside_a_view_or_a_batch_is_that_ones_alone` | test, integration | two callers ask by turns of one commit and each reads their own; a design that is served and one that is not read alike to a caller who may read neither, and neither is looked for; the finds are counted: none for a design that rests on no other, one for each design rested on; one design is held at a time |
| | | A change's spread is carried with one design held at a time, each design's references read once, under one clock, and a design it did not reach is named with why. Built on 2026-12-22 (build 8, step 4): the other tests of `crates/host/tests/reflow2_hub_walk.rs`, `crates/tools/tests/through_tools_alone_and_proposals_apart.rs::every_served_tool_is_handed_only_what_its_access_says`, and `crates/host/tests/over_http.rs::a_call_on_a_hub_is_aimed_and_a_read_runs_on_each_member_the_call_may_read` | test, integration | the finds a call makes are counted, and are the same when its reply is made again to fit a size; a design read and not walked in time says where the change goes on in it; `propagate_from` is handed no finder; over HTTP, with one place beside the hub, a change in one member is carried into another and into the hub |
| | | `claim_region` and `release_claim` answer as reflow2 0.105.0 answered them. Built on 2026-12-21 (build 7, step 6): `crates/tools/tests/reflow2_claims.rs::claim_region_and_release_claim_answer_as_reflow2_does` makes again the 33 calls reflow2 was captured answering on two designs (`crates/tools/tests/captured/claims.json`), `mint_seat` first, and holds every reply, refusal and stored claim to reflow2's; `a_claim_offers_no_hint_and_a_seat_points_to_claim_region`, `a_claim_carries_the_seat_passed_else_the_sessions_own_and_never_the_gateways` and `a_seat_this_process_handed_out_reads_unknown_where_it_serves_many` in the same file, and `crates/kinds/src/claims.rs`' own tests, hold the seat and its liveness; `crates/host/tests/reads_do_not_grow.rs` holds each tool's reads the same on a design ten times larger | test, acceptance | for the two claim tools, the same replies and the same stored claims as reflow2 0.105.0, apart from the refusal of a Contributor that is not there, which says to record it where reflow2 names `add_contributor` ([interface 10](interfaces/10-the-tools-as-a-client-sees-them.md), section 8) |
| | | No text names a skill that is not served. Built on 2026-12-22: `crates/tools/tests/names_only_served.rs::no_text_names_a_skill_that_is_not_served` | test, unit | every tool's entry and `draw_edges` item as served, the skill texts, the opening instructions and the pointer, the schema as described and every string in the code are read for a skill of reflow2's 36, or its slash command, that `get_skill` does not serve; a word that reads as one and is none is listed with why |
| | | A text that asks for a report on flo2-core says where it goes. Built on 2026-12-29: `crates/skills/tests/where_a_report_goes.rs` | test, unit | each paragraph of the opening instructions, the pointer and the skill texts that calls something worth reporting names the section that says where, or is followed by it; that section names a place that needs only a shell and a person, sends nothing before the person has said yes, and says what to leave out; the words as they stood before are found |
| | | No description of the schema's names a tool that is not served. Built on 2026-12-22: `crates/tools/tests/names_only_served.rs::no_description_of_the_schemas_names_a_tool_that_is_not_served` and the tests of `crates/schema/src/said_otherwise.rs` | test, unit | every description `describe_schema` can send, of a type, a property or a link, is read for a name among reflow2's 200 tools that is not served; a word or a `draw_edges` item is listed with its place and why; each edit finds reflow2's words once in every place it names and in no other, and nothing else of the schema differs from reflow2 0.105.0's |
| | | No text served calls the program reflow2. Built on 2026-12-23: `crates/tools/tests/names_only_served.rs::no_text_calls_the_program_reflow2` and `::a_text_that_calls_the_program_reflow2_is_found`, and `crates/tools/tests/its_own_name.rs` for the comparison with reflow2's recorded replies | test, unit | every text that is read for a skill's name (two rows up), and the sections of the instructions, the help of the command line, the plugins, the container's entry, the installer and build-gate's script, are read for the name; each place it stands is listed, as a sentence about reflow2 itself or a name another program reads, with why |
| | | Where a reply shows who wrote something and no agent was named, the member `who_acted` says "unknown agent" beside reflow2's fields, which keep reflow2's words and values. Built on 2026-12-21 (build 7, step 7): `crates/tools/tests/who_acted.rs` calls each of the twelve tools whose replies show an author link or a question's answer, and holds the member where no agent was named and its absence where one was, where the writer is itself an agent and where nothing shows a writer, that nothing stored changes, that no write is refused for naming none, and that a list fitted to a budget shows the same rows and paging and budget fields with the member as without it; `crates/tools/tests/added_one_place.rs` holds that no reply reflow2 gave holds the member, so each comparison with reflow2's captured replies takes it off by name and nothing else | test, integration | the template item the owner chose on 2026-12-17, its first stage, as interface 10, section 11, sets it out: a blank agent is never read as a person, and nothing of reflow2's answer is changed |
| | | A refusal that says what is needed to create a record names what the tool takes. Built on 2026-12-28: `crates/host/tests/a_refusal_names_what_the_tool_takes.rs`, over the program itself | test, integration | every tool that takes a record's id is called with the id and what its schema demands; each name a refusal asks for is an argument of that tool, and given what it asked for, the tool writes the record |
| | | In a hub a thing is written once, in the design it is about, and each design says how far behind its source it is. Built on 2026-12-28: `crates/host/tests/a_thing_is_written_once.rs` and `crates/host/tests/a_need_written_twice.rs`, on the program's own call path | test, acceptance | on a made-up hub of three designs a repeated need, a need that belongs lower and a design behind its source are each named, and of the other writes, needs and designs none is; what a person said stays is not asked about again; and a design brought up to date is behind no more |
| | | flo2-core is built without its module for increments, and works on a design with a plan and on one with none. Built on 2026-12-30: `crates/host/tests/without_planning.rs`, in a step of its own of the check | test, integration | the three tools about increments are refused with the reason, each report says that no increment is read, a plan the design holds is kept as it is, and the rule that a plan is not lost still holds |
| | | A design goes out as SysML with nothing lost unseen. Built on 2027-01-01: `crates/sysml/tests/a_design_in_sysml.rs`, `crates/tools/tests/alone/files.rs` for the reply and the file, `crates/host/tests/a_design_goes_out_as_sysml.rs` over the real modules, and `crates/host/tests/without_sysml.rs` for a flo2-core built without the module | test, integration | a design that holds every type of record, every value of every fixed list and every type of link is written out, and each record and link is in the text or counted in the report, once; no person is named by a record of theirs; only a need met in full reads satisfied. That the text is SysML is shown by the standard's own software, run by hand ([detailed design 17](detailed-design/17-sysml.md), section 5) |
| | | Work that is moved sooner is answered with what it needs first and what is pushed back. Built on 2026-12-30: `crates/host/tests/work_is_moved_sooner.rs`, and `crates/planning/tests/alone/moved_sooner.rs` for the module alone | test, acceptance | on the plan of a garden pavilion the reply names every unfinished thing the work needs in an order it can be done in, those of other increments with it, what can start now, the longest chain, the increments pushed back and what has no need recorded; the change is made; and what is read for it does not grow with the design |
| | | An increment is marked before the next one is started. Built on 2026-12-30: `crates/host/tests/an_increment_is_marked_first.rs`, and `crates/planning/tests/alone/left_unmarked.rs` for the module alone | test, acceptance | on the plan of a village park a session that goes on from a finished increment is refused and nothing is written; once that one is marked arrived, or waits for the owner's answer, the same call goes through; the waiting one reads `planned` and is listed for the owner; and leaving one with an open step, and every other write, go through |
| | | A budget says its total, what is left of its limit and each part that gives nothing usable, and the write that moves it says so. Built on 2026-12-31: `crates/checks/tests/how_a_budget_stands.rs`, `crates/kinds/src/calculation/tests.rs` for a share that follows a quantity, and `crates/host/tests/a_number_is_worked_out.rs` over the program's own call path | test, acceptance | on a small drone one part's weight is changed, and the reply names the total before and after, what is left, and the decision that rests on it |
| | | A number a decision states is named until it says where it came from. Built on 2026-12-31: `crates/checks/tests/a_number_with_no_origin.rs`, the tests in `crates/checks/src/shared/stated_numbers.rs` for which numbers are read, and `crates/host/tests/a_number_is_worked_out.rs` over the program's own call path | test, acceptance | on a small bridge and a small drone each length, weight, time and price a decision states is named, and a date, a count and a share are not; it is named no more once a calculation, a quantity or a finding joined to the decision gives it, or once a person said whose word it is; and nothing is refused |
| | | A requirement says why it is wanted, and what the accepted ones do not say is counted. Built on 2026-12-31: `crates/checks/tests/what_requirements_do_not_say.rs`, `crates/tools/tests/alone/replies_from_checks.rs` for the reply, and `crates/host/tests/a_requirement_says_why.rs` over the program's own call path | test, acceptance | on a school garden and a small ferry each accepted requirement with no source, reason, check or need is counted and the weightiest five are named; what a decision, a whole or a check beside it says counts as said; a design that states no need is asked once; an answer ends one question and no other; a proposed one is not asked, and nothing is refused |
| | | A belief that stops being true names what rested on it. Built on 2026-12-31: `crates/checks/tests/what_rested_on_a_belief.rs`, `crates/tools/tests/alone/replies_from_checks.rs` for the reply, and `crates/host/tests/a_belief_ends.rs` over the program's own call path | test, acceptance | on a small bakery the write that says the mill has stopped names exactly the decision, the requirement, the function and the shelf that rested on it, by way of what, and not the oven; whichever tool ends it; `loop_status` is not clean until each that rests on it directly is answered for; a finding that is no belief says nothing |
| | | What may go wrong is a record of its own, and a design holds one once its owner says it may. Built on 2026-12-31: `crates/checks/tests/what_may_go_wrong.rs`, `crates/tools/tests/alone/replies_from_checks.rs` for the reply, `crates/graph/tests/a_design_is_kept.rs` and `crates/schema/tests/interface_check.rs` for the versions, and `crates/host/tests/a_design_holds_risks.rs` over the program's own call path | test, acceptance | on a street festival an open risk with no owner, no answer or nothing it threatens is asked about, the worst first, and once for each increment it touches; one that happened names exactly what it threatened, and `loop_status` is not clean until each is answered for; a design under the first version of the schema refuses a risk in words to put to its owner, holds one after an accepted decision says so, and cannot take that back while it does; the second version adds that one type and changes nothing else |
| | | A failed run takes the claim back. Built on 2026-12-31: `crates/checks/tests/what_a_failed_run_takes_back.rs`, `crates/tools/tests/alone/replies_from_checks.rs` for the replies, and `crates/host/tests/a_failed_run.rs` over the program's own call path | test, acceptance | on a village hall whose drill fails, `loop_status`, `detect_gaps` and both forms of `graph_report` name the drill, the day and the function it no longer shows, and no status moves; a run that skipped it and a status set by hand give nothing back, and a run that passes does; a function whose check nobody can run again is counted as claimed |
| | | Settling a decision shows what already rests on it, and the person is asked first when it is much. Built on 2026-12-31: `crates/checks/tests/what_rests_on_a_decision.rs`, `crates/tools/tests/alone/the_asks.rs` for the question, and `crates/host/tests/a_decision_shows_what_rests_on_it.rs` over the program's own call path | test, acceptance | on a small house the built things and decisions on the foundation are counted, and what is planned or given up is not; with four the count is said; with five the write is refused by every tool that could settle it, and nothing is written, until the answer is kept with the decision; and a decision that replaces another counts what rested on that one |
| | | A part that is given many functions and holds no parts is asked about. Built on 2026-12-30: `crates/checks/tests/one_part_with_many_functions.rs`, and `crates/tools/tests/alone/replies_from_checks.rs` for the reply | test, acceptance | on a bridge and a lamp the part given ten functions, or six that are three in four of all, is named; one that is divided, told in a design of its own, withdrawn or answered for is not; `clean` stays as it is, and the answer that one box is right is said back |
| | | Before a change the part it belongs to and that part's interfaces are handed over. Built on 2026-12-30: `crates/checks/tests/what_a_change_works_within.rs`, and `crates/tools/tests/alone/replies_from_checks.rs` for the reply | test, acceptance | on a greenhouse, from the function, from the drawing that carries it out or from the part, the reply names the part, what it may use and its interfaces with their specs; a function given to no part and an interface with no word on it are said; what is withdrawn is left out |
| | | A function whose work sits in parts other than its own is asked about. Built on 2026-12-30: `crates/checks/tests/work_in_other_parts.rs`, and `crates/tools/tests/alone/replies_from_checks.rs` for the reply | test, acceptance | on a sailing boat a function carried out in another part is named with where the work sits, one with none of it at home first; work inside or around its own part is not; what cannot be told is counted; and the answer that it is meant holds until the work turns up in yet another part |
| | | A finding that states a cause is asked whether it was looked for, though it is no defect. Built on 2026-12-30: the tests in `crates/kinds/src/root_cause.rs`, and `crates/tools/tests/a_defect_says_whether_its_cause_was_looked_for.rs` for the three tools | test, acceptance | a finding that says what a cause is is written and asked in its own words, whichever tool writes it; one that says the cause is not known, one that says whether it was looked for, and one whose words stood there before are not |
| | | A number is worked out in the call that saves it, its calculation is kept, and it follows what it came from. Built on 2026-12-31: `crates/kinds/src/calculation/tests.rs` for the module alone, and `crates/host/tests/a_number_is_worked_out.rs` over the program's own call path | test, acceptance | on a small drone the total weight and what the motors lift for each gram are worked out from the weights in the calls that save them; one weight is changed, by either of two tools, and the total and the decision are both named with the number before and after, in that write; and a sum of a weight and a length is refused with nothing written |
| | | The acceptance suite. Built on 2026-12-22 (build 8, step 7): `crates/host/tests/the_acceptance_pass.rs::every_captured_call_is_answered_as_reflow2_answers_it_over_input_and_output` and `::every_captured_call_is_answered_as_reflow2_answers_it_hosted_behind_the_gateway`, and for a hub `crates/host/tests/reflow2_hub.rs::every_call_on_a_hub_is_answered_over_the_protocol_as_reflow2_answers_it` and `crates/host/tests/reflow2_hub_walk.rs::a_change_through_a_hub_reaches_over_the_protocol_what_it_reaches_in_reflow2` | test, acceptance | each kept tool, called as a client calls it, replies as reflow2 0.105.0 does, but for the differences named in one place (section 6) |
| | | Every reflow2 server test that calls a kept tool is held here, or its difference is named. Built on 2026-12-22 (build 8, step 7): `crates/host/tests/reflow2s_tests_are_sorted.rs`, and `crates/host/tests/as_reflow2s_tests_ask.rs` for what no recorded call holds | test, acceptance | each of the 1,063 is named once, and what it points to is there (section 6) |
| | | The owner has every difference in one list. Built on 2026-12-22 (build 8, step 7): `crates/host/tests/the_differences_are_listed.rs` | test, acceptance | every row of interface 10, section 8, is on [the list](differences-from-reflow2.md) once, and so is each difference the comparison met that no document names |
| | | A design whose links all say how much they cover is reported as reflow2 reports it, and one whose links do not is asked about it. Built on 2026-12-23: `crates/host/tests/the_acceptance_pass.rs::where_every_link_says_it_covers_all_every_report_is_as_reflow2_gave_it`, `crates/checks/tests/a_part_is_never_read_as_the_whole.rs` and `crates/tools/tests/a_part_and_the_whole.rs` | test, acceptance | every recorded report is asked for again with each silent link said to cover all, and is reflow2's in every field; as recorded, it differs in what those links decide and in nothing else; and each report reads each case as the others do |
| 3 | Every design on flo2.io can be imported without losing anything | Every flo2.io design goes in and comes out with the same content hash. Since 2026-12-23 that is said of a design whose words hold no hidden character: an import takes such characters out and says so, and one of the 80 designs of section 10 holds some | test, acceptance | nothing was lost or changed on the way through, but for what the reply names |
| | | An import keeps what it replaces of a record the design holds, and names it. Built on 2026-12-23: `crates/tools/tests/exchange_handlers.rs::an_import_over_a_record_keeps_what_it_held_and_names_it` and `::a_snapshot_the_document_brings_is_neither_taken_twice_nor_written_over`, and `crates/exchange/tests/interface_11.rs::an_import_into_an_empty_design_is_asked_to_keep_nothing_and_stores_the_document_alone` | test, integration | nothing a design held is lost to a file with no word of what it was, and a design moved or restored into an empty one is the file's alone |
| | | Every flo2.io design's export is checked against the 0.105.0 schema, before building | measurement, system | whether any real design holds something the import tool would refuse, which decides whether "keep everything" is built. Run on 2026-12-02: none does (section 10) |
| | | The check set of interface 11 | test, integration | the ten points of that document |
| 4 | It does a few things well and is small enough to explain | The one page is read back by a fresh agent and by one person, who is the owner (their word, 2026-12-26). Done: two agents on 2026-12-24, the owner on 2026-12-26 | demonstration, acceptance | someone new can say what it does after reading the one page |
| 5 | It holds its budgets at the everyday size and serves 100 people at once | The six tool limits and opening are met at the everyday size | measurement, system | section 5 |
| | | The same timings are taken on the owner's largest stored design | measurement, system | how the times grow with size. It has no pass mark until the owner sets one |
| | | 100 callers at once are served on the present box | measurement, system | the requirement's second half. The load and its pass mark are in section 5; the limits `host` needs come from the run |
| 6 | Its performance and scalability are optimized | The six tool limits and opening (as above) | measurement, system | section 5 |
| | | Reads do not grow with the size of the design | test, integration | a tool that reads one record reads the same number of stored items on a small design and on a large one, counted by the read counter of interface 3. Establishing a call's caller reads the same on a design of 10 contributors as on one of 10,000, for a write and a read that succeed (built on 2026-12-20, `crates/host/tests/the_stages.rs::a_call_that_succeeds_reads_the_same_to_establish_its_caller_at_ten_contributors_and_at_ten_thousand`; interface 9, section 8) |
| 7 | It is very modular | The build refuses a use the module list does not allow | test, system | a use between modules that the list does not name fails the build |
| 8 | It runs on a person's machine for a coding agent, and hosted behind flo2.io | A coding agent uses it on a person's own machine | demonstration, system | it starts over stdio and an agent reads and writes a design through it |
| | | flo2.io's gateway, unchanged, serves a design through flo2-core | demonstration, acceptance | a signed-in person lists the tools, reads, writes and settles. It is done first against a copy of the gateway away from the live site; pointing the live flo2.io at flo2-core is a deploy and waits for the owner's word. What the gateway sends with each call is read as interface 12 says since 2026-12-21 (build 7, step 4), held over HTTP with the metadata the gateway sends, in `crates/host/tests/over_http.rs`: the caller it names, its seat and the design's owners taken, and a signature naming another refused with nothing written (`behind_the_gateway_the_caller_is_the_one_it_names_and_a_signature_naming_another_is_refused`); with no gateway named, a read and a proposal answered and a settle and an approver refused (`with_no_gateway_a_call_reads_and_proposes_and_cannot_sign_or_settle`); nothing one call sent seen by the next (`what_the_gateway_sent_with_one_call_is_not_seen_by_the_next`); and a call past its time stopped with nothing written (`a_call_past_its_time_is_stopped_and_writes_nothing`). A member the call did not list is refused and never opened (`crates/host/src/session.rs::a_member_the_call_did_not_list_is_refused_and_never_opened`). An acknowledgement is recorded as reflow2 records it on a design served for others since 2026-12-21 (build 7, step 5): behind the gateway an approver must be the caller, with the caller established and no approver named it is written with reflow2's note, and where nothing establishes the caller it is refused, signed or not, with nothing written; 31 calls reflow2 0.105.0 was captured answering over HTTP, behind a stand-in for the gateway and with none named, made again with every reply, refusal and stored acknowledgement reflow2's (`an_acknowledgement_served_for_others_is_recorded_and_refused_as_reflow2_does`; interface 13, section 8). The agent the gateway names is taken for every write, and a write naming none is answered, since build 7, step 4; held since step 7 (2026-12-21) by `behind_the_gateway_the_agent_it_names_is_taken_for_every_write_and_a_write_naming_none_is_not_refused`, in the same file: the writer's credit, an approval, a link drawn and an answer each carry the agent named beside the person, and the same writes naming no agent are answered, and say "unknown agent" where their writer is shown. That the gateway always sends the agent it knows is flo2.io's side, split off by the owner on 2026-12-20. A design is made, and a copy of one, as flo2.io has the engine make them since 2026-12-22 (build 7, step 9), a design made while the program runs served with no restart (`a_design_made_while_the_program_runs_is_served_with_no_restart_and_one_removed_is_no_such_design`, `a_copy_made_as_flo2_io_makes_one_is_a_design_of_its_own_with_the_same_records`); and the container flo2.io's start command runs is made by `docker/`, its entry held by `the_containers_entry_starts_the_program_with_flo2_ios_settings_and_arguments` and the image started and tried by `docker/smoke.sh` in the release's workflow, which publishes no image ([detailed design 13](detailed-design/13-host.md), R9). The run against the copy of the gateway was made on 2026-12-22 (build 7, step 10): a trial kept with the gateway in flo2's private repository runs it at commit 286440f, unchanged, against flo2-core on made-up designs, and shows through its own public door that a signed-in person lists the tools, reads, writes and settles, each write credited to her with the agent beside her; that the gateway signs a settling call the chat left unsigned, where the same call straight to flo2-core is refused; that a person who may not read a design is refused and flo2-core is never asked for it; and that a design the gateway makes, and a copy it makes, are served. The people and the agent are recorded in the designs beforehand, since the gateway records them with `add_contributor`, which is not kept here; the owner decided on 2026-12-22 that it will call `create_node`. What flo2.io has to settle before it is moved is in [detailed design 13](detailed-design/13-host.md), section 8. Pointing the live flo2.io at flo2-core stays to come, on the owner's word |
| | | Hosted, every design is copied while the program serves. Built on 2026-12-22 (build 8, step 5): on SIGUSR1, with `--checkpoint-dir`, as reflow2 0.105.0, held over the program itself in `crates/host/tests/over_http.rs`: a design being written to and one not open are copied, every write made meanwhile is answered, and each copy opens with the content hash of a commit that was made (`a_copy_of_every_design_is_taken_on_the_signal_while_one_is_written_to_and_opens_as_it_was`); a stop during a copy answers the call running and leaves no set that reads as whole (`a_stop_during_a_copy_leaves_no_whole_set_and_the_call_running_is_answered`); signals during a copy make one more set after it (`a_second_signal_during_a_copy_makes_one_more_set_after_it`); with no folder for the copies the signal is logged and the program goes on (`with_nowhere_to_put_a_copy_the_signal_is_logged_and_the_program_goes_on`); and a folder for them inside the folder of designs is refused at start (`a_folder_for_the_copies_inside_the_folder_of_designs_is_refused_at_start`). The unit tests of `backup.rs` hold that a design that cannot be copied, for want of room on the disk or any other reason, is named and the rest are copied, and those of `designs.rs` that a copy counts against the designs open at once and turns no request away | test, system | a backup needs no stop of the program. Whether flo2.io's nightly backup uses it is flo2.io's choice |
| 9 | It is built on the latest official MCP SDK for its language | It speaks the protocol through the official Rust SDK at its latest release | inspection, system | the SDK named in the build is the official one, at its latest release on the day of the check. Moved to `rmcp` 3.17.0, released that day, on 2026-12-22 (build 8, step 6), and to 3.17.1, released on 2026-12-28, on 2027-01-01 ([detailed design 13](detailed-design/13-host.md), section 3) |
| 10 | It ships as a plugin in Claude Code's format and the agent plugins spec | The plugin validates and installs in both formats. Built on 2026-12-18 (build 6, step 8): the check on GitHub runs `claude plugin validate` (Claude Code 2.1.349) and `tools/check-agent-plugin.py`, which validates `plugin.json` and `mcp.json` against the Agent Plugins 1.0.0 schemas; `crates/host/tests/the_plugin.rs` installs the program the check builds with `tools/install.sh` into an empty folder, starts it by the plugin's own command line, lists its tools, and holds that a read in an empty project folder makes nothing there and the first write makes `./.flo2/graph`. Shown working on 2026-12-20 (build 6, step 9), in the same file, on the program installed so: started as Claude Code starts it, in the project's folder with `CLAUDE_PLUGIN_ROOT` naming another, two sessions share one design, each reading back what the other wrote, and nothing is written into the plugin's folder; started in its plugin's own folder as an Agent Plugins client starts it (`PLUGIN_ROOT`), it asks the client for its folders, keeps the design in the first, and a second session started the same way shares it, while a client that names no folder is refused every call with nothing written ([detailed design 13](detailed-design/13-host.md), R9). Each way, once the design is there, or in a session started where it is, the agent is shown the tools and the skills: the tool list, `get_instructions` and three skill texts by `get_skill` answer (2026-12-20, `the_plugin.rs`, `shows_the_tools_and_the_skills`). Written on 2026-12-21 (build 7, step 9): on a pushed tag, `.github/workflows/release.yml` builds the program on each of the four machines the install script names, runs it, and installs its archive there with `tools/install.sh`, the sum checked; the archives and `checksums.txt` are packed and summed by `tools/pack-release.sh`, which `the_plugin.rs` uses to make the release's files it installs ([detailed design 13](detailed-design/13-host.md), R9). Installing from a published release waits for the first release tag, which is the owner's | demonstration, system | each format's own validation passes, and an install gives a working server |
| 11 | Its dependencies are reviewed and updated monthly | A dated dependency review exists for each month, in the design. The first is December 2026's, the month of the first code | inspection, system | each dependency has its version, the latest there is, and the reason where it was not moved; and the checks passed after the moves |
| 12 | Its structure comes from a step-back look at reflow2's structure and architecture | Each finding of the step-back look is answered, or named as not answered. Read a second time on 2026-12-24, by a reader who had not written the documents | analysis, system | section 8 |
| 13 | Proper systems engineering is done on it | The order of work was kept, and every requirement has a check | review, system | requirements, then structure, then interfaces, then checks, then code; and no requirement without a check |
| 14 | Hosted, only the gateway can reach flo2-core's port | The host's setup is inspected: the port is bound to the machine's own loopback address, as flo2.io's engine is today, and a connection from another machine is refused. Decided on 2026-12-04: `host` listens there unless the operator names another address, and where one is named the inspection shows that nothing but the gateway reaches it. Built on 2026-12-21 (build 7, step 1): `host` binds the address `--http` names exactly as given, as reflow2 does, and has no default; a port alone is refused, so loopback is listened on when the operator names it, as flo2.io names `127.0.0.1:8900`, and an address off the machine with no host allowed is warned of (`crates/host/tests/over_http.rs`). The inspection of the host's setup stays the check. Made on 2026-12-22 (build 7, step 10) by the trial of the gateway, on the machine it ran on: `ss -ltn` lists the port once, at 127.0.0.1, a connection there is accepted, and one to the machine's own other address is refused, where a listener bound to that address is accepted. Tried from a second machine the same day: refused, where a listener on every address at the same port is accepted. The host flo2.io runs on is inspected when it is moved | inspection, system | nothing but the gateway reaches flo2-core, which asks for no proof of identity and no encryption of its own. Added on 2026-12-03. It is a check of the host's setup, not of flo2-core's code |

### The twelve principles

The owner accepted twelve principles from reflow2's design into flo2-core's. They are held across the whole program,
so no row above is theirs alone, and each has its own check here. Built on 2026-12-23 (build 8, step 8). Where a test
held a principle already it is named and no other was written. Each new test was seen to fail once on a copy broken on
purpose, and so was at least one of those named for the first, third, fifth, sixth and eighth. A test holds that the
table is whole and that every test it names is there (`crates/host/tests/the_principles.rs`).

| Principle, by its id in the design | Check | What it shows |
|---|---|---|
| `req:a-change-record-carries-why-it-happened-in-the-same-act` | `crates/tools/tests/reflow2_replies.rs::add_change_event_answers_as_reflow2_answered` and `crates/tools/tests/search_design.rs::a_word_only_a_changes_rationale_holds_is_found` | one call of `add_change_event` records what changed, why, how the reason came to be known and what it touched, and the reason is found by its words |
| `req:a-default-must-not-assert-what-nobody-chose` | Set aside until flo2-core is accepted, by the owner's decision of 2026-12-22 (`dec:build-8-is-eleven-steps-recorded-replies-are-the-acceptance-suite-and-the-load-runs-on-flo2-ios-own-server-2026-12-22`, point 4) | nothing until then: a priority nobody gave is stored as `medium` and a lineage nobody gave as `original`, as in reflow2. The principle is met, and its test written, after acceptance |
| `req:a-repair-suggestion-never-proposes-fabricating-a-relationship` | `crates/tools/tests/reflow2_defects.rs::the_defect_checks_find_what_reflow2_finds` | of every defect reflow2 finds on eight made-up designs, the ones whose repair would be a link nobody stated offer no repair and say why; the ones that take away, join or decide keep theirs |
| `req:a-requirement-knows-where-it-came-from` | `crates/host/tests/the_principles.rs::a_requirement_says_whether_it_was_stated_split_from_another_or_brought_in_by_a_decision` and `crates/host/tests/the_principles.rs::a_requirement_split_by_the_names_child_and_parent_is_split_that_way_round` | the three are told apart wherever a requirement is read, and a piece and a derived one lead to what they came from |
| `req:a-state-the-design-deliberately-chose-is-not-reported-as-a-defect` | `crates/tools/tests/reflow2_defects.rs::the_defect_checks_find_what_reflow2_finds`, `crates/tools/tests/reflow2_findings.rs::the_checks_from_unsatisfied_requirements_to_the_unit_sweep_find_what_reflow2_finds`, `crates/tools/tests/reflow2_defects.rs::an_acknowledged_defect_is_found_and_set_apart` and `crates/tools/tests/a_built_function_is_named.rs::a_withdrawn_function_is_not_named_until_the_withdrawal_is_taken_back` | a record an accepted decision parks is no defect and no need asked about, and one a proposal parks still is; an acknowledged defect is set apart; a function withdrawn is not asked about |
| `req:as-designed-against-as-built-divergence-is-detectable` | `crates/tools/tests/reflow2_reconcile_artifacts.rs::reconcile_artifacts_answers_and_writes_as_reflow2_does` and `crates/tools/tests/reflow2_reconcile_artifacts.rs::a_drift_event_recorded_here_is_raised_until_it_is_resolved` | a file that changed, is gone, or is not in the design is found from what was seen of the files, and stays raised until it is answered |
| `req:every-artifact-traces-to-the-intent-it-serves` | `crates/host/tests/the_principles.rs::a_file_is_followed_to_the_need_it_serves_and_a_break_on_the_way_is_named` | from the file to the need and back the thread is whole; each link taken away is named as a gap, and a file that serves nothing is a defect, whoever wrote it |
| `req:one-program-holds-several-designs-and-a-session-says-which-one-it-works-on` | `crates/host/tests/over_http.rs::two_designs_in_one_folder_are_each_served_at_their_own_address_and_a_write_on_one_is_not_seen_on_the_other`, `crates/host/tests/over_http.rs::a_session_is_known_only_at_the_design_address_it_was_opened_at` and `crates/host/tests/over_http.rs::a_request_for_no_design_is_not_found_and_nothing_is_written` | what one design holds is not in the other; a session is of the one design it was opened at; a call that names none is answered by none |
| `req:text-from-outside-is-neutralised-at-the-boundary-and-the-neutralisation-is-reported` | `crates/host/tests/the_principles.rs::every_tool_that_writes_keeps_no_hidden_character_and_says_what_it_took_out` | every tool on the served list that writes and takes a text stores none of the characters a person does not see, and says which it took out and from where, `import_graph` among them since 2026-12-23, which stored a document as given until then, as reflow2 does |
| `req:the-agent-never-authors-what-requires-accountable-sign-off` | `crates/tools/tests/reflow2_skills_and_instructions.rs::the_opening_text_is_reflow2s_less_what_is_not_carried` | an agent is told as its session opens, before it designs anything, what it does not write, agreed by the owner on 2026-12-23: what it must meet and who signs it are recorded instead |
| `req:the-user-never-needs-systems-engineering` | A trial with a stand-in for the person (the same decision, point 6): one agent plays a person with no background in systems engineering, another works two made-up designs with them. Run by hand, and recorded in the design | the person is asked plain questions and answers them, and the design they end with is theirs |
| `req:whether-intent-has-been-delivered-is-computed-never-asserted` | `crates/host/tests/the_principles.rs::whether_a_requirement_is_delivered_is_worked_out_and_no_call_can_say_it` | the three reports that say it agree, no status and no property moves them, and a check that no longer passes does. Since 2026-12-23 a function that is built and checked does not deliver a need either until somebody has said that it is all of it |

**Seven rules of the knowledge graph template** have a test each: four since the same day, and the last three since 2027-01-01:

| Rule | Check | What it shows |
|---|---|---|
| Identity (`req:kg-template-t6-a-reference-across-designs-is-a-reviewed-identity-link`) | `crates/host/tests/the_principles.rs::a_shared_name_joins_no_two_records_and_the_link_that_does_says_who_and_why_and_is_undone` | two records of one name stay two, in one design, through an import, and in two designs read through a hub; the link that joins them says who drew it, why, and that it is only suspected, and is undone |
| Claims (`req:kg-template-t3-each-sources-support-kept-and-confirmation-named`) | `crates/host/tests/the_principles.rs::two_sources_of_one_statement_are_both_kept_and_an_acceptance_names_who_gave_it` | each source of a statement keeps its name on it, the words another call replaced are kept whole, a disagreement is a link between both, and nobody accepts in another's name |
| Visibility (`req:kg-template-t7-derived-answers-only-use-what-the-reader-may-read`) | `crates/host/tests/a_marked_record.rs::a_marked_record_comes_back_from_no_tool_to_a_caller_who_may_not_see_it` | every tool on the served list, called over HTTP on a hub that has the marked design among its members, pins it and refers to it: about 4,000 answers to three callers who may not read it hold no mark, and are the answers given where there is no such design; each reading tool that says anything of a design gives the mark to a caller who may |
| Assurance (`req:kg-template-t10-key-reads-answer-the-same-after-migration-and-restore`) | `crates/host/tests/the_key_reads.rs::a_copy_made_while_writes_go_on_answers_as_the_design_did_and_so_does_the_design_started_again` | the key reads, named once (section 6), are answered as reflow2 0.105.0 answers them, and after a restore as before the copy, with the times of each record and the schema version. That the data is whole, that what came in is valid and that the answers agree are said apart |
| Whether it looked (`req:kg-template-t4-no-check-reports-none-found-when-it-did-not-look`) | `crates/checks/tests/whether_it_looked.rs::on_a_design_that_holds_nothing_each_check_that_needs_something_says_what` | on a design that holds nothing, and on ones that leave out what a check needs, no check says that it found none: each says what was not there to look at. The other tests of the file hold the same for a run out of time and for a change that names nothing it changed |
| Derived (`req:kg-template-t5-derived-results-name-their-rule-and-inputs`) | `crates/host/tests/what_is_kept_worked_out.rs::the_text_index_is_the_one_result_kept_and_it_names_its_rule_version_and_point` | on a design in a folder, once every report was asked, the text index is the one result kept beside the store, and its mark says the version of its rule, the design and the commit; one of another version, of another design or behind is brought right before it is asked. What is held in memory is gone with the program that made it |
| History (`req:kg-template-t2-every-fact-carries-agent-principal-and-two-clocks`) | `crates/host/tests/a_status_says_how_it_moved.rs::whichever_tool_moves_a_status_the_record_says_who_and_when` | whichever tool moves a status, the record keeps the status before and after, the day it was written, the day it took effect where that was said, the person and the agent, or "unknown"; a write that leaves the list out or sends another changes nothing of it |

What a person may read is a whole design, and the gateway says so on each call ([interface
12](interfaces/12-what-the-gateway-sends.md), section 3). That the gateway itself refuses a person at the address of a
design they may not read was shown by the trial of section 10 of that document.

## 3. Each rule of the project and its check

| Rule | Check | Method, level |
|---|---|---|
| Code passes the formatter and the linter with no warnings | The formatter and the linter pass with no warnings | test, system |
| A module uses only the modules its entry lists | The build refuses a use the module list does not allow (requirement 7). A module an entry lists for its tests only may stand among the dependencies of the crate's tests and nowhere else (added 2026-12-15) | test, system |
| A module other programs are built with too is kept once, in the repository of shared modules (added 2026-12-27; `store` is the first) | Every shared module is taken at one commit, named whole and in one place, and no folder of `crates/` holds it too (`crates/host/tests/module_uses.rs`). Every check below that reads a module's source reads a shared one at that commit, and its interface document with it (`crates/host/tests/shared/the_modules.rs`). A document that moved leaves a page with a link here, and is there at that commit (`crates/host/tests/status_lines.rs`). The module's own tests, on both stores, run in its own repository on each change to it, and not here | test, system |
| Each module is tested alone, with stand-ins for every module it uses, on the writing side as well as the reading side; the list of those that are not only gets shorter, and a new module is on it from its first change (the owner's requirement of 2026-12-23) | A test lists every module of the module list and says for each whether it is tested alone, and holds each answer to the code (`crates/host/tests/tested_alone.rs`, added 2026-12-23). It reads every name of another module that a module's source uses and sorts it: plain (a trait a stand-in answers, a value, a constant, a small function of its arguments alone, and all of `schema`, which is data) or real (everything else, and so any new name). A module is tested alone when nothing real stands in its source but in the named functions that open or hand back the real thing below; when the test files named for it use a stand-in, name nothing real and call none of those functions; and when those tests ask every function it offers, but for the ones listed; a function of the module's own trait, which its joining file and its tests' stand-in both answer, is what it asks and not one it offers. A module may name one joining file, which answers the module's own trait with the real modules below; every function in it hands its ask on and decides nothing, it may keep one place that is made empty, and no other file and no test alone names what it makes. All fourteen are (eight since 2026-12-23, `checks`, `exchange`, `hub` and `callpath` since 2026-12-26, `host` and `tools` since 2026-12-27): `store`, `schema` and `skills`, which use no module; `graph`, on `store`'s stand-in; `views`, on `graph`'s stand-in design; `search`, on that and `views`' stand-in results; `kinds`, on `graph`'s stand-in design and its write batch, `views`' stand-in results and `search`'s stand-in for the one ask made of it, all its functions asked; `checks`, on `graph`'s stand-in reader and `views`' stand-in results, with `kinds` used only for rules that are handed what `checks` read itself; `exchange`, on `graph`'s stand-in design and its import batch, but for the one function that opens a real one; `reconcile`, on its own; `hub`, on `graph`'s stand-in reader and stand-ins of its own for the finder, an open design and the functions of `kinds` and `exchange` it is handed (`crates/hub/tests/alone/`); `callpath`, on `graph`'s stand-in design, with tools, a finder and an answer to its trait `Below` that its own tests make (`crates/callpath/tests/alone/`), its joining file `src/as_it_runs.rs`; `tools`, on `graph`'s stand-in design and stand-ins of its own for all that its trait `Below` asks of the modules below (`crates/tools/tests/alone/`), its joining file `src/as_it_runs.rs`; and `host`, which is a program and so is tested in its own source, on an answer to its trait `Below` that its tests make: a store that is a folder with one file, a design that is what the file holds, and a call path with six tools (`crates/host/src/alone/`), its joining file `src/as_it_runs.rs`. No module uses `host`, so no interface document lists its functions: the ones its files make public are what its tests are held to asking. None is on the second list, and the number allowed there is 0. The test fails when a module is on neither list, when one is added to the second beyond the number allowed or the number is not lowered with one taken off, when a module needs one module more or fewer than its entry says, and when it has become testable alone. Not seen by it: a method called on a value whose type is never named, what a plain type's own method does (but for the two of `views` that read a design, which are listed by name and count as real), and on which type a function of an asked name was called | test, system |
| Each module's public names are the names its interface documents list (added 2026-12-14) | A test reads every module's public names from its source and the section "The names in the code" of the interface documents, and fails when they differ either way. Every module is under it: the last five (`graph`, `schema`, `tools`, `checks`, `kinds`) came under it on 2026-12-15, and the test's list of modules still to come is gone, so a new module is under it from its first change. Where a module defines two types of one name, a function is read as offered by the one its `impl` block sits beside, and the test says what it cannot tell apart. The same file holds how each public function is called (added 2026-12-16): a second test reads each public function's arguments and answer from the source, and its line in the section "How each function is called" that follows the names in each interface document, and fails when a function has no line, a line has no function, or the two differ in a name, an argument's name, a type, the order, the receiver, a bound or the answer; spacing and line breaks are not compared. It reads every function the names check lists and the functions of every public trait, which the names check does not list, for all thirteen modules that offer names. Its failure prints the lines as they should read, so a change to how a module is called cannot merge without its interface document changing in the same pull request. Where a module is built on a shared one of its name, as `schema` is since 2026-12-27, a type handed on from it is listed by its name, and the functions of that type are held to the shared module's own document, in its repository | test, system |
| A record-type or link-type name in a module's source comes from `schema`'s table (added 2026-12-14) | A test reads every module's source by Rust's own tokens and fails on a string literal that is exactly a declared type name, naming the file, the line and the constant to use (`crates/host/tests/type_names.rs`). It fails too on a constant of a module's own whose whole value is one of the table's, a second name for one type (added 2026-12-15). Code built only for tests may write a name out; a longer text that contains a name is not a name. Every module is under it; there is no list of exceptions | test, system |
| `graph` reads no schema of its own: the schema is handed to it when a design is opened (added 2026-12-15) | A test reads `graph`'s source by Rust's own tokens and fails where it names either function of `schema` that hands out the program's one schema, naming the file and the line. Code built only for tests, and the documentation, may name them: there `graph` is its own caller (`crates/host/tests/graph_is_handed_its_schema.rs`) | test, system |
| A design's schema version moves only when its owner says so (decided 2026-12-17) | A commit leaves the version a design is written under as it was, and a design under a version the program does not know, newer or not, is refused with every file of it as it was. Built on 2026-12-22 (build 8, step 6): the shared `graph`'s `src/open.rs`, `a_commit_leaves_the_version_a_design_is_written_under_as_it_was`; `crates/host/src/designs.rs`, `a_design_written_under_a_version_not_known_is_refused_with_every_file_as_it_was` | test, integration |
| A file change has its change record first | Every changed registered file has its change record and its checksum | inspection, system |
| No module is written before its interfaces and checks are in the design | The review of requirement 13 | review, system |
| A requirement or decision changes status only on the owner's word | The review of requirement 13 | review, system |
| A refusal is raised and the guard is not weakened | The review of requirement 13 | review, system |
| A question marked in the code never merges open: it is settled and its document changed in the same pull request (added 2026-12-14) | A test counts the marks in the code and fails when one is added, or when one is taken out and the allowed number is not lowered with it. 23 stood on 2026-12-14; the number only goes down. It reached zero on 2026-12-15, each of the 23 settled in its document, and no mark may merge now | test, system |
| A document's word on what is built agrees with the code (added 2026-12-15) | Each interface document and detailed design carries one line under its status, beginning `**Built:**` or `**Not built:**`, that names its modules and builds. A test reads it and fails when it says built while a module it names holds no code, or not built while one holds code; when the modules it names are not the ones the index of the detailed designs gives the document; when it waits for a build that is closed (the build under way is stated once, in `AGENTS.md`); and when any document under `docs/` still carries the sentence that said no code existed (`crates/host/tests/status_lines.rs`). Not held: which build a module's first code came in, and whether everything a document describes is built | test, system |

## 4. Each interface and its check set

Each interface document ends with a section, "What a check of this interface would show". That list is the check
set for the interface. It is not copied here, so that it is written in one place.

| # | Interface | Level | Points | Where the list is |
|---|---|---|---|---|
| 1 | [Storage](interfaces/01-storage.md) | unit, on both stores, in the repository of shared modules | 8 | section 8 |
| 2 | [Schema](interfaces/02-schema.md) | unit | 5 | section 8 |
| 3 | [Read view and write batch](interfaces/03-read-view-and-write-batch.md) | integration | 10 | section 8 |
| 4 | [A kind's rules](interfaces/04-a-kinds-rules.md) | integration | 8 | section 10 |
| 5 | [List of changes](interfaces/05-list-of-changes.md) | integration | 6 | section 9 |
| 6 | [A check](interfaces/06-a-check.md) | integration | 7 | section 9 |
| 7 | [A tool](interfaces/07-a-tool.md) | integration | 8 | section 9 |
| 8 | [Find a design by its id](interfaces/08-find-a-design-by-its-id.md) | integration | 6; built on 2026-12-22 (build 8, step 1): the last, and the first as far as the finder goes. Built on 2026-12-22 (build 8, step 2): the two tools that read a pinned design through it. Built on 2026-12-22 (build 8, step 3): the other four, with where a call is aimed and the replies put together. Built on 2026-12-22 (build 8, step 4): a change's spread carried on. Built on 2026-12-22 (build 8, step 12): the designs a design pins, on a person's own machine | section 9 |
| 9 | [A session](interfaces/09-a-session.md) | integration | 7 | section 8 |
| 10 | [The tools as a client sees them](interfaces/10-the-tools-as-a-client-sees-them.md) | integration | 8 | section 10 |
| 11 | [The import and export file](interfaces/11-the-import-and-export-file.md) | integration | 10 | section 9 |
| 12 | [What the gateway sends](interfaces/12-what-the-gateway-sends.md) | integration | 8 | section 10 |
| 13 | [What a kind offers](interfaces/13-what-a-kind-offers.md) | integration | 7 | section 8 |
| 14 | [Derived results](interfaces/14-derived-results.md) | integration, in the repository of shared modules | 7 | section 5 |
| 15 | [Text search](interfaces/15-text-search.md) | integration, in the repository of shared modules | 10 | section 5 |
| 16 | [The skill texts](interfaces/16-the-skill-texts.md) | integration | 4 | section 8 |

All sixteen are tests, except the eighth point of interface 12, which is an inspection of the host's setup
(requirement 14). The three outward interfaces (10, 11, 12) are also checked by the acceptance checks of
requirements 1, 2, 3, 5 and 8 above.

A point in a check set that depends on something not yet decided in its document is written when that is decided.
Interfaces 1, 6 and 7 are proposals the owner has not agreed in any part. Interfaces 13 to 16 were written on
2026-12-03 at the owner's word; they state what other documents already say, and nothing in them is newly agreed.

## 5. The speed limits

Decided by the owner on 2026-12-02, but for `loop_status`'s and `add_capability`'s, below. Each is on a design the
size of reflow2's own (about 9,500 records), on flo2.io's present box, with the design already open, except the
last.

| What | Limit |
|---|---|
| `get_node` | 1 second |
| `search_design` | 1 second |
| `add_change_event` | 1 second |
| `replace_text` | 1 second |
| `detect_gaps` | 5 seconds |
| `propagate_from` | 5 seconds |
| `loop_status` | 5 seconds |
| `add_capability` | 1 second |
| Opening the design | 1 second |

flo2's nightly timing run is the judge. The seventeen tools that joined the starting set had no limit of their own;
two tools have been given one since. `loop_status` was given its limit on 2026-12-18, as `detect_gaps` has, with
step 6 of the increment "a change leaves something owed", when its reading came to say whether a carrier back from
the build is overdue ([interface 10](interfaces/10-the-tools-as-a-client-sees-them.md), section 11); it is held in
`crates/host/tests/tool_timing.rs` beside the six. `add_capability` was given its limit of 1 second on 2026-12-18,
as the other writes have, by the owner's ruling on step 7 of the same increment, when its reply came to say whether
a module delivers the function it made (interface 10, section 11, "Every write: the reply field `with_no_module`");
it is held in the same test. Measured that day, release build, on the made-up design of the timing run: 0.068 s.

### Measured on flo2.io's box on 2026-12-15

**The limits are met on the box.** The owner allowed the run on 2026-12-15. flo2-core's program (main `b11d8f5`, a
release build) was copied into a work folder on the box and timed there with the nightly run's own session script
and plan, as they are installed on the box, on a copy of reflow2's own design from that morning's backup: 9,498
records and 83,086 links. Each round imported reflow2's export of the copy into a new store, then timed one
session. reflow2 0.105.0 was timed beside it in its container, started as the nightly run starts it. Four rounds of
flo2-core and three of reflow2, in seconds; only times and sizes were read from the answers. Nothing on the box
was restarted or changed, and the work folder was removed.

| What | Limit | flo2-core, slowest of four | flo2-core, all four | reflow2 0.105.0, three rounds |
|---|---:|---:|---:|---:|
| Opening the design | 1 | 0.14 | 0.12 to 0.14 | 3.46 to 3.79 |
| `get_node` | 1 | 0.05 | 0.04 to 0.05 | 0.14 to 0.15 |
| `search_design` | 1 | 0.01 | 0.01 | 0.02 |
| `propagate_from`, the first after the design is opened | 5 | 4.34 | 3.81, 4.34, 3.92, 3.96 | 13.45 to 13.98 |
| `detect_gaps` | 5 | 4.24 | 3.22, 4.24, 3.22, 3.35 | 6.60 to 6.67 |
| `add_change_event` | 1 | 0.02 | 0.01 to 0.02 | 0.07 to 0.11 |
| `replace_text` | 1 | 0.01 | 0.01 | 2.26 to 2.33 |
| `loop_status`, after `detect_gaps` | none yet | 2.06 | 1.80 to 2.06 | 9.88 to 10.14 |
| `what_next` | none yet | 0.09 | 0.08 to 0.09 | 0.21 to 0.22 |
| `open_questions`, after `detect_gaps` | none yet | 0.01 | 0.01 | 0.02 |
| `graph_report`, after `loop_status` | none yet | 1.70 | 1.34 to 1.70 | 2.15 to 2.23 |
| `closure_report` | none yet | 0.21 | 0.17 to 0.21 | 0.39 to 0.43 |
| `choices_in_doubt` | none yet | 0.55 | 0.42 to 0.55 | 0.82 to 0.88 |
| `repair_report` | none yet | 0.02 | 0.01 to 0.02 | 0.05 |
| `release_includes_all`, the largest release | none yet | 0.04 | 0.03 to 0.04 | 0.09 |
| Reading the export into a new store (not a limit) | | 7.3 | 7.0 to 7.3 | |

What the run is not:

- **It was made once, by hand.** No nightly run is pointed at flo2-core, so nothing would say if a later change
  put a call over its limit on the box.
- **flo2-core ran straight on the box**, as a user with no rights, not in a container. Its opening time does not
  include starting a container; reflow2's does.
- **The box was otherwise idle.** The slowest round of `propagate_from` and `detect_gaps` began while the box was
  still settling from the run before it; the other three began near idle.
- **The margin on the first `propagate_from` is 0.7 to 1.2 s.**

### Measured with build 5, step 11, on 2026-12-15, off the box

**Not on flo2.io's box, so this does not pass the limits: it says where flo2-core stood before the run there,**
which is the section above.

What was run: flo2's own timing script (`ops/flo2-tool-timing-session.mjs`, one program over stdio, each call
timed once, the plan's order), on a four-core laptop (Intel N95), against throwaway copies of two real designs
taken from flo2.io's backup of that day. One is reflow2's own design, which is also the largest design stored:
9,498 records and 83,086 links, two thirds of the links a release's to what it ships. The other is the second
largest: 3,486 records and 10,507 links. flo2-core read each from its export; reflow2 0.105.0 ran on a copy of
the design's own store. Three rounds each; the middle one is given, in seconds. Only times and sizes were read
from the answers.

| What | Limit | flo2-core, 9,498 records | reflow2 0.105.0, same | flo2-core, 3,486 records | reflow2 0.105.0, same |
|---|---:|---:|---:|---:|---:|
| Opening the design | 1 | 0.11 | 1.92 | 0.11 | 0.53 |
| `get_node` | 1 | 0.05 | 0.12 | 0.02 | 0.03 |
| `search_design` | 1 | 0.01 | 0.01 | 0.01 | 0.01 |
| `propagate_from`, the first after the design is opened | 5 | 3.91 | 12.28 | 0.19 | 0.53 |
| `detect_gaps` | 5 | 2.95 | 4.33 | 0.37 | 0.82 |
| `add_change_event` | 1 | 0.01 | 0.08 | 0.01 | 0.08 |
| `replace_text` | 1 | 0.01 | 1.34 | 0.01 | 0.39 |
| `loop_status`, after `detect_gaps` | none yet | 1.40 | 6.52 | 0.40 | 1.91 |
| `what_next` | none yet | 0.07 | 0.15 | 0.02 | 0.04 |
| `open_questions`, after `detect_gaps` | none yet | 0.01 | 0.01 | 0.00 | 0.01 |
| `graph_report`, after `loop_status` | none yet | 1.15 | 1.38 | 0.23 | 0.29 |
| `closure_report` | none yet | 0.18 | 0.26 | 0.04 | 0.07 |
| `choices_in_doubt` | none yet | 0.36 | 0.55 | 0.03 | 0.06 |
| `repair_report` | none yet | 0.02 | 0.03 | 0.01 | 0.02 |
| `release_includes_all`, the largest release | none yet | 0.03 | 0.06 | 0.01 | 0.03 |
| Reading the export into a new store (not a limit) | | 6.1 | | 1.4 | |

Asked by itself on a commit nothing has been asked of, on the larger design: `loop_status` 4.3, `open_questions`
2.6, `graph_report` 2.3 after `open_questions`. Asked again with nothing written in between: `detect_gaps` 0.01,
`loop_status` 0.4, `open_questions` 0.01, `graph_report` 1.2, and `propagate_from` 0.9.

**The first run, before three changes, did not hold the limits.** `propagate_from` took 10.5 s, and `detect_gaps`
4.7 s, which is within its limit on the laptop only. Each cause was found by sampling the program while it
answered, and is recorded in the design:

1. **The centrality measure** took 9.3 s of `propagate_from`'s 10.5, about four tenths of it making and freeing
   lists for every source. It is worked out without them, to the same bits: 3.1 s
   ([detailed design 4](detailed-design/04-views.md), section 6).
2. **Reading a stored value** wrote two errors for every text value before reading it as text, and every
   property of every record read came through it: about half of `detect_gaps` and `loop_status`. It is read by
   hand ([detailed design 2](detailed-design/02-schema.md)).
3. **The findings of a run of the checks were not kept with the view**, though interface 6, section 8 says they
   are, so every report worked every check out again on every call: `open_questions` took 4.6 s each time and
   `graph_report` 9.1 s. They are kept ([interface 6](interfaces/06-a-check.md), section 8).

**What is still open.**

- **The box: measured since, in the section above.** Before the run this page estimated, from reflow2's nightly
  times there (1.1 to 1.6 times its laptop times), that flo2-core's first `propagate_from` would take between
  4.5 and 6.3 s on the box and `detect_gaps` between 3.4 and 4.7 s. Measured: 3.8 to 4.3 s and 3.2 to 4.2 s.
- **A nightly run pointed at flo2-core** is not installed; the run on the box was made once.
- **`propagate_from` after a write.** Since 2026-12-17 the design network and the centrality measure are kept
  through every write that leaves the network as it was, told from the commit's list with no read: an item
  scheduled for an increment, a link to a review record, a second link between two neighbours. Until then any
  record made or deleted of a type the network holds, and any coupling link, dropped both. On the test machine
  the walk after a write that schedules items took 2.13 to 2.79 s before and takes 0.009 to 0.022 s since
  ([detailed design 7](detailed-design/07-checks.md), "The walk after a write that leaves the network as it
  was"); the box has not been timed with it. A write that does change the network still drops both, which is
  the subject of the next change of the same increment: the measure is then worked out again by the next
  `propagate_from`, about 3 s of the 3.9 on the box. The measure can be worked out on several threads with the
  same bits, which would divide that by the cores; `views` has no threads of its own today. Decided by the owner
  on 2026-12-15: it stays on one thread unless the first `propagate_from` is over 5 s on the box, and it was
  not, so one thread stands.
- **The seventeen tools without a limit** are timed above where they read a whole design; none has a limit yet.
- **The first `propagate_from`, and how `views` is compiled** (2026-12-17). A file added to `views` that day
  changed how the compiler split the crate into units. The centrality measure, of which no line changed, then
  took 2.73 to 2.74 s where it had taken 2.53 to 2.55 s, timed alone six times each on the test machine on the
  made-up design. Since then `views` is compiled as one unit in a release build (`Cargo.toml`), and the measure
  took 2.53 to 2.56 s. Through the program the first call took 2.60 to 2.65 s before that day's change, in six
  runs, and 2.63 to 2.72 s after it with the setting, in six. On the box the margin on that call is 0.7 to 1.2 s
  (above), and seven hundredths of 3.8 to 4.3 s is about 0.3 s. The box has not been timed since the run above
  ([detailed design 7](detailed-design/07-checks.md), "The first call, and how `views` is compiled").

**How it is run.** On a made-up design of the everyday size (9,636 records and 84,261 links, with 120 releases
shipping their share of it, so that it is linked as much as the real one):
`cargo test -p host --release --all-features --test tool_timing -- --ignored --nocapture`. It fails when a
limited tool is over its limit, is refused or answers nothing, and when the made-up design holds fewer links for
its records than the everyday one. On the test machine (eight cores) on 2026-12-15: opening 0.34 s,
`propagate_from` 2.74 s, `detect_gaps` 1.14 s, the other four under 0.02 s. On a real design, with flo2's own
plan: set `FLO2_CORE_TIMING_EXPORT` and `FLO2_CORE_TIMING_PLAN`. The centrality's own time against reflow2's way:
`cargo test -p views --release --lib -- --ignored --nocapture`. A second test of the timing file gives the
made-up design open increments with plans of real size and times `propagate_from` on them, the first ask about
a plan, and a write that schedules 200 items at once; what it measured on 2026-12-17 is in
[detailed design 7](detailed-design/07-checks.md), "What it costs in time, with the ids kept".

### A change's spread carried into a hub's other designs

`propagate_from`'s limit of 5 seconds is for one design. Through a hub its walk goes on into others, and what bounds
the whole is the call's clock, 25 seconds from when the call arrived ([interface
8](interfaces/08-find-a-design-by-its-id.md), rules 5 and 11): a design not reached by then is named. Measured on
2026-12-22 (build 8, step 4) on the test machine, a release build, on made-up designs open in memory:

| What | Seconds |
|---|---:|
| the hub alone, of the everyday size, first and again | 2.42 and under 0.01 |
| the same with five more of the everyday size, each entered from the one before, first and again | 12.14 and 0.02 |
| a call on every one of the six, all asked before | 0.09 |
| the hub asked again, with sixty members of about 1,000 records whose references are read and none is entered | 0.01 |

So a design entered costs what `propagate_from` costs on it, nearly all of it the centrality measure, which is kept
until that design's network changes; and a design asked and not entered costs next to nothing, but for its opening
when it is not open. The 25 seconds are then about ten designs of the everyday size the first time on the test
machine. On flo2.io's box, where the first call on such a design took 3.8 to 4.3 seconds (above), they are five or
six, the call's own among them; the box was not timed with this. Asked again, the walk finds the measures it worked
out kept.

`cargo test -p host --release --test reflow2_hub_walk -- --ignored --nocapture`

### A premise another design holds

`get_node`'s limit is 1 second. What a design's reasoning rests on in others is read before every call on it that may say
something of its reasoning, and nothing of it is kept, so it costs each time. Measured on 2026-12-25 on the test
machine, a release build, on made-up designs open in memory: a hub and a mill of the everyday size, each with twenty
claims ten steps above their ground, and twenty designs of about 1,000 records with one such claim each. The hub rests
on forty records in those 21 designs.

| What | First, seconds | Again |
|---|---:|---:|
| `get_node` on a claim resting on one of the hub's own, or on twenty, where nothing rests elsewhere | 0.003 and 0.013 | under 0.001 and 0.005 |
| the same two, on the hub that rests on 21 designs | 0.028 and 0.038 | 0.009 and 0.017 |
| on a claim resting on one record of the mill; on twenty of the mill's; on one in each of twenty designs | 0.028 to 0.030 | 0.008 to 0.009 |
| on a claim resting on one record of the mill, by a caller who may read the mill alone | 0.004 to 0.005 | 0.004 |
| `loop_status`, where nothing rests elsewhere | 0.64 | 0.06 |
| `loop_status`, on the hub that rests on 21 designs | 0.68 | 0.47 |

So a claim pays for all its design rests on and not for its own premises alone, about 0.4 thousandths of a second for
each design rested on once it is open and was asked before. What a whole design owes on its reasoning is worked out again
at each call where some of it rests elsewhere. Opening a design that is not open is not in these numbers.

`cargo test -p host --release --test reflow2_premises_elsewhere -- --ignored --nocapture`

### A line of reasoning read back

`reasoning_report` has no limit of its own; the reports that have one are given 5 seconds. Measured on 2026-12-25 on
the test machine, a release build, on the made-up design of reasoning alone (6,004 records, 6,930 links), open in
memory, each call first made on a design nothing was asked of before:

| What | First, seconds | Again | Characters |
|---|---:|---:|---:|
| the whole; from the 400th claim | 0.32 | 0.27 | 29,999 and 29,899 |
| the whole, held to 3,000 characters (the least it answers there is more) | 0.48 | 0.40 | 5,327 |
| the whole, 500 claims in 400,000 characters | 0.41 | 0.36 | 399,238 |
| one claim of a few steps | 0.08 | 0.001 | 4,723 |
| one claim in the middle of a chain of 2,000 steps, and the last of it | 1.5 and 2.6 | 1.3 and 1.7 | 29,286 and 29,548 |
| `get_node` on the same three claims | 0.004 to 0.06 | under 0.001 to 0.08 | about 2,100 |

The report reads 500 claims at most, so a claim far up a chain is the dearest read. `cargo test -p tools --release
--test reasoning_read_back -- --ignored --nocapture`

### A step of an argument written whole

`add_inference` has no limit of its own; the everyday writes are given 1 second. Measured on 2026-12-25 on the test
machine, a release build, open in memory, before and after the reply said what the step turned refuted: three runs of
each in turn in one job, the middle one given. Each step concludes a new claim, on a design nothing was read of but
for the `add_requirement` that wrote that claim; the last row of each design is a step that makes an objection hold:

| Design | The step | First, seconds: before, after | The same step again: before, after |
|---|---|---:|---:|
| reasoning alone, 6,004 records and 6,930 links | on a claim taken as given | 0.015, 0.015 | under 0.001, under 0.001 |
| the same | on a claim in the middle of a chain of 2,000 steps | 0.016, 0.018 | 0.003, 0.003 |
| the same | on a claim that rivals object to | 0.025, 0.046 | 0.012, 0.03 to 0.06 |
| the same | refutes a claim in the middle of the chain | 0.017, 0.023 | not measured |
| the largest of the load's, 9,506 records and 83,050 links | on a requirement, and on two claims steps conclude | 0.07 to 0.08, 0.07 to 0.08 | under 0.002, under 0.002 |
| the same | refutes a claim a step concludes | 0.097, 0.097 | not measured |

What is added is the reading of the claims the call names that something objects to, once before the write and once
after it; a claim nothing objects to is read no further.

A design with no reasoning pays nothing for the tool: what no step is on is asked nothing more. `cargo test -p tools
--release --test a_step_written_whole -- --ignored --nocapture`

### The load that "100 people at once" means

Decided by the owner on 2026-12-02. The numbers were put forward by the agent as a first definition that can be run
on the present box. They are not a measurement of real use, and the owner can change them. On 2026-12-03 the
owner changed one row and added one, after flo2.io's logs were read (section 12); each says so.

| What | Value |
|---|---|
| Connections | 100 |
| Designs they are spread over | 25, one of them the owner's largest stored design |
| Calls | each connection makes one every 5 seconds, which is 20 a second in all |
| Reads and writes | 43% of the calls read and 57% write, as counted from real use (below). Changed by the owner on 2026-12-03 from 80% and 20% |
| What the run starts from | at most 64 designs open, and an unused one closed after 15 minutes: what flo2.io uses today. Decided on 2026-12-03 |
| How long | 10 minutes |
| Where | flo2.io's present box |

It passes when the limits above hold for 95% of calls, and no call is refused except with "busy" that succeeds
when tried again.

Memory is read during the run at named points. One of them is the text index's writing buffer, which in reflow2
is 50 MB for each open design (section 8, row 71). The run is also what sets the limits `host` needs: how many
designs are open at once, when an unused one is closed, and how many calls are in flight. The 64 designs and 15
minutes in the table are where the run starts; the lasting limits are what the run shows.

### Which tools the calls of the load are

Decided by the owner on 2026-12-03: each tool's share of the load is its share of real use, counted from flo2.io's
call log (section 12). Every one of the 66 kept tools was called there at least once, so every one is in the
load. Over the load's 12,000 calls, a share of 1% is 120 calls.

| Tool | Reads or writes | Calls counted | Share of the calls to the 66 |
|---|---|---:|---:|
| `get_node` | reads | 6,233 | 18.80% |
| `search_design` | reads | 3,929 | 11.85% |
| `replace_text` | writes | 2,086 | 6.29% |
| `add_requirement` | writes | 1,812 | 5.47% |
| `add_decision` | writes | 1,802 | 5.44% |
| `record_finding` | writes | 1,356 | 4.09% |
| `add_change_event` | writes | 1,201 | 3.62% |
| `add_artifact` | writes | 1,074 | 3.24% |
| `scan_nodes` | reads | 1,008 | 3.04% |
| `add_verification` | writes | 913 | 2.75% |
| `add_capability` | writes | 867 | 2.62% |
| `review_relations` | writes | 789 | 2.38% |
| `loop_status` | reads | 763 | 2.30% |
| `set_decision_status` | writes | 737 | 2.22% |
| `set_artifact_checksums` | writes | 722 | 2.18% |
| `get_skill` | reads | 513 | 1.55% |
| `propagate_from` | reads | 458 | 1.38% |
| `link_artifact` | writes | 456 | 1.38% |
| `create_edges` | writes | 401 | 1.21% |
| `governed_by` | writes | 357 | 1.08% |
| `draw_edges` | writes | 323 | 0.97% |
| `authored_by` | writes | 311 | 0.94% |
| `add_constraint` | writes | 301 | 0.91% |
| `detect_gaps` | reads | 272 | 0.82% |
| `create_edge` | writes | 263 | 0.79% |
| `create_nodes` | writes | 262 | 0.79% |
| `answer_question` | writes | 257 | 0.78% |
| `plan_epoch` | writes | 246 | 0.74% |
| `ask_question` | writes | 245 | 0.74% |
| `set_capability_status` | writes | 237 | 0.71% |
| `get_instructions` | reads | 224 | 0.68% |
| `set_verification_status` | writes | 218 | 0.66% |
| `set_requirement_status` | writes | 201 | 0.61% |
| `realizes` | writes | 200 | 0.60% |
| `describe_schema` | reads | 180 | 0.54% |
| `delete_edge` | writes | 175 | 0.53% |
| `find_tools` | reads | 170 | 0.51% |
| `snapshot_before_change` | writes | 159 | 0.48% |
| `claim_region` | writes | 146 | 0.44% |
| `set_requirement_lineage` | writes | 124 | 0.37% |
| `arrival_delta` | reads | 120 | 0.36% |
| `add_epoch` | writes | 105 | 0.32% |
| `release_claim` | writes | 100 | 0.30% |
| `open_questions` | reads | 75 | 0.23% |
| `genesis` | writes | 72 | 0.22% |
| `add_release` | writes | 58 | 0.17% |
| `design_identity` | writes | 57 | 0.17% |
| `closure_report` | reads | 54 | 0.16% |
| `mint_seat` | reads | 52 | 0.16% |
| `release_includes_all` | writes | 50 | 0.15% |
| `graph_report` | reads | 47 | 0.14% |
| `create_node` | writes | 43 | 0.13% |
| `external_dependency` | writes | 40 | 0.12% |
| `gap_to_prompt` | writes | 40 | 0.12% |
| `export_graph` | reads | 39 | 0.12% |
| `reconcile_artifacts` | writes | 37 | 0.11% |
| `what_next` | reads | 30 | 0.09% |
| `acknowledge_gaps` | writes | 28 | 0.08% |
| `unclaimed_findings` | reads | 21 | 0.06% |
| `delete_node` | writes | 20 | 0.06% |
| `set_closure_criterion` | writes | 19 | 0.06% |
| `set_quality_target` | writes | 18 | 0.05% |
| `upstream_status` | reads | 14 | 0.04% |
| `receive_from_design` | writes | 10 | 0.03% |
| `send_to_design` | writes | 10 | 0.03% |
| `import_graph` | writes | 2 | 0.01% |
| | | **33,152** | |

**Decided on 2026-12-03: the split of reads and writes is the measured one.** The first definition said 80% of
the calls read and 20% write. Counted from real use, 43% of the calls to the 66 tools read and 57% write. Shares
taken from the counts give the measured split, so the two could not both hold, and the owner took the measured
one. It mirrors real use, and it is the harder load, because writes to one design go one at a time and reads do
not wait. Also decided: a tool whose share comes to less than one call in the run is called once, so that all 66
are exercised. Since the owner's word of 2026-12-18 that is every tool listed: 70 from build 6, 72 from build 7,
step 6, the 74 from build 8, step 2, the 76 with `reasoning_report` and `add_inference`.

### The load's harness, its rehearsal on the test machine, and the runs on flo2.io's box

**The pass mark is met on flo2.io's box, with 64 designs open** (2026-12-24, on the owner's word that day; [how such
a run is done](the-load-run-on-flo2-io.md)). It was not met there the day before, and what was changed in between is
points 6 to 8 below. Everything here is made-up designs and made-up people.

Each run is the same 12,396 calls in ten minutes over 25 designs, in a container of 1 GiB with no finished answer kept.
Times are in seconds, and each is the 95% of that tool's calls over every design, from the first try to the answer.

| | 2026-12-23, 64 designs open | 2026-12-24, 64 designs open |
|---|---:|---:|
| `get_node`, 1 second | 0.015 | 0.010 |
| `search_design`, 1 second | **1.129** | 0.565 |
| `add_change_event`, 1 second | 0.523 | 0.108 |
| `replace_text`, 1 second | 0.409 | 0.145 |
| `add_capability`, 1 second | **1.561** | 0.742 |
| `detect_gaps`, 5 seconds | **5.890** | 0.739 |
| `propagate_from`, 5 seconds | **12.013** | 2.010 |
| `loop_status`, 5 seconds | **9.290** | 1.547 |
| Calls with a limit that were within it | 95.9% | 99.3% |
| Refused, or told "busy" | 0 | 0 |
| Records and links written, and not there at the end | 8,845 and 0 | 8,845 and 0 |
| Memory at its highest, as counted for the container | 737 MiB | 845 MiB |
| **The pass mark** | **not met** | **met** |

- **It is one run.** The slowest call of it took 6.0 seconds, a write.
- **On the largest design alone** `add_capability`'s 95% was 1.029 seconds, a little over its limit. The pass mark is
  on all the designs together; every other tool holds its limit there too.
- **With 8 designs open the same load is not served there.** That run was stopped after 4 minutes and 54 seconds by the
  rule that ends one when the box's load is over 8 for two minutes, so it is not judged as a run. In its first 280
  seconds `get_node`'s 95% was 10.1 seconds and `loop_status`'s 11.0, 842 calls were answered only after being told
  "busy", and 14 were refused after half a minute of trying; the box's processors were in use 60% of the time, where
  with 64 open it was 30%.
- **flo2.io itself was healthy throughout**: its status page answered within a fifth of a second, and nothing restarted.

**The harness** is `tools/load/load.py`, with `designs.py`, `callers.py` and `mix.json` beside it, in Python's
standard library. It starts no server and stops none: it drives a program that is running behind the gateway's
header.

- **The designs.** Twenty-five. The largest holds 9,498 records and 83,086 links, as the largest stored on flo2.io
  did on 2026-12-15, and is about 50 MB written as reflow2 writes an export, as that one is, with shorter ids; the
  second is the second largest's size, four are over 4 MiB, and the rest run down to some fifty records. The words
  are made up, and drawn as often as words are in real text.
- **One more, of reasoning alone**, which `load.py reasoning` writes and no run makes its calls on, so that a run on the
  twenty-five compares with the runs before it: 600 claims with their steps, some objected to and some answered, 40
  circles of objections with 60 claims laid over them, one chain of 2,000 steps, and 30 rivals that each go against
  every other. It is there to time how a line of reasoning is worked out.
- **The callers.** A hundred connections, each with a session, a person, a seat and an acting agent the header
  names, each making a call every 5 seconds: 12,000 in all, dealt by the shares of the table above, and every one of
  the 76 tools at least once. A write that needs another first (a claim to release, a question to answer) makes it,
  some 400 calls more. They read and change what the design came with and what they wrote themselves.
- **How the connections are spread.** The definition says 25 designs and not how. As real use is (section 12): 26 on
  the largest design, 42 on the next four, and 32 on the other twenty. It is the harder of the two for the tools
  with a limit, since the limits are for a design of that size. Four on each is measured beside it.
- **What it judges.** Each tool with a limit on its own 95%, then all of them. A call told "busy" is made again
  after the wait it was told, and its time runs from the first try. A call refused for any other reason fails the
  run, and so does a tool never called.
- **What it reads each second**, from outside the program: its memory as the machine counts it and as docker shows
  it, its open files, the disk written, its processor time, and `/readyz`, which since this step says the designs
  open, the calls being answered and waiting, and the memory the stores share, each against its limit.
- **Every write is looked for at the end**: each record with the values it was given, and each link, in every
  design's export (`load.py check`).
- **It is not what is slow.** The calls are made by four processes and timed before an answer is read as JSON. In
  the middle a call left within a millisecond of its time, and the program's liveness address, asked each second
  beside the load, answered in 0.6 milliseconds in the middle and 1.4 at its 95%.

**Where the program stood before this step** (main `2d101bb`, the numbers the documents start from, the whole test
machine): the pass mark was not met. `loop_status` was within its 5 seconds for 77.5% of its calls and took up to
14.9, `propagate_from` for 91.0% and up to 10.8, `detect_gaps` for 93.9% and up to 8.5. A write to the largest
design took up to 4.0 seconds. No call was refused, and no write was lost.

**What was slow, and why.** Each cause was found by a measurement that could have shown it wrong, and is answered in
the program with a test. None changes an answer.

1. **The memory the stores share was full of empty write buffers**, so blocks were read out of the files again and
   again ([detailed design 1](detailed-design/01-store.md), section 6). After three minutes of load `loop_status`'s
   95% was 10.2 seconds; with a budget of 1,024 MB in place of 128, 2.5; with the 128 and write buffers that take 64
   KiB at a time in place of 512, 2.8, for 114 MiB less memory and four tenths less processor time.
2. **Every write to a design waited for the centrality measure** while a `propagate_from` worked it out ([detailed
   design 4](detailed-design/04-views.md), section 3). The writes that took seconds all had one beside them on the
   same design. With a lock for the build and another for what is held, the slowest write of the ten minutes took
   0.5.
3. **The centrality measure on one thread** is over the limit on processors as slow as the box's: in the rehearsal
   held to the box, 76% of `propagate_from`'s calls were within 5 seconds on one thread. It is worked out on up to
   four, with the same bits. The owner's decision of 2026-12-15 was one thread unless the first `propagate_from`
   takes over 5 seconds on the box; alone there it took 3.8 to 4.3, and with 100 callers beside it only the
   stand-in has been measured.
4. **Small answers waited 40 milliseconds** for the client's system to acknowledge their first part ([detailed
   design 13](detailed-design/13-host.md), "A request, hosted"). `get_node`'s 99% went from 41 milliseconds to 4.
5. **The gap checks and the loop's reading asked the store for the same links again and again** ([detailed design
   3](detailed-design/03-graph.md), section 6). Sampled while it answered, the program spent more than half of both
   there. They now say first that they will ask for nearly every link, and the view reads them once: alone on the
   largest design, `detect_gaps` went from 1.1 seconds to 0.6 and `loop_status` from 2.0 to 1.0.

**What was still dear, and what was done next** (2026-12-23 and 24). With processors held to a slower box than the rehearsal's,
four processors with 72% of their time taken, the same calls did not hold their limits: the program asked for more
than was left. Sampled there, the centrality measure was 35% of all the processor time it used, `loop_status` 22%, and
the rest of `propagate_from` 7%. None of what follows changes an answer. The same writes were made in the program before
and after, on the 25 made-up designs, and every report was asked of both after each: 21,317 calls,
and no reply differed but by the clock (its times, how long a call took, and the ids and hashes made from a time) and by
the number of the process in a seat's name. Among the writes were 410 that withdraw or drop something or bring it back.

6. **What a view holds is carried from commit to commit**, records as well as links, decoded ([detailed design
   3](detailed-design/03-graph.md), section 6). It was the links' bytes, for one view, and nearly every reading of the
   whole design comes after a write. `propagate_from` says that it will ask for everything, too. All open designs
   together hold at most 256 MiB so, and the one least recently asked is let go of first.
7. **The centrality measure takes half the processor time**, with the same bits ([detailed design
   4](detailed-design/04-views.md), section 6): neighbours are kept as sets, a record linked to one other has the walk
   of that one, and a record with the same neighbours as the one just before it has that one's.
8. **A link that says nothing of itself is judged against the schema once** for its type and the types it joins, in the
   check of stored records and links.
9. **A change's walk keeps each path once** and copies no string only to look something up.

Three minutes of the load on the processors so held, on designs made afresh, 3,900 calls each, no other job on the
machine:

| | Before | After |
|---|---:|---:|
| Processor time used, seconds | 136.4 | 74.2 |
| `propagate_from`, 95%, limit 5 seconds | 13.0 | 3.6 |
| `loop_status`, 95%, limit 5 seconds | 9.4 | 1.2 |
| `detect_gaps`, 95%, limit 5 seconds | 4.5 | 0.6 |
| Calls with a limit that were within it | 96.9% | 99.7% |
| Memory at its highest, as docker shows it | 426 MiB | 516 MiB |
| The pass mark | not met | met |

One run each. The slowest of the 50 calls of `propagate_from` took 13.9 seconds before and 4.3 after.

One caller on the largest design, the first call after a write, no other job on the machine, in seconds of processor
time, six calls each: `propagate_from` 3.3 to 3.8 before and 1.5 to 1.9 after, `loop_status` 1.0 and 0.3, `detect_gaps`
0.5 and 0.15, `graph_report` 1.4 and 0.6. The program then held 128 to 131 MiB before and 163 to 164 after.

**Eight of the largest designs in 1 GiB.** Eight designs as large as the largest made-up one, 8 open at most, in a
container of 1 GiB with no swap, each written to and asked the whole-design reports without a pause for 90 seconds, once
before and once after. The program was not ended for memory either time, and never reached the container's limit. What it
held itself was 656 MiB at the highest before and 681 after; with the files' pages the system keeps for it, and lets go
of when they are wanted, 891 and 928. That is what sets the 256 MiB: with 384, tried before the last changes, it held 867,
and was at the container's limit time and again. One of these designs takes 64 MiB held whole, so not all eight fit at
once; the links of all eight do, and they are what the last of the room is kept for. The slowest `graph_report` took 19.0
seconds before and 16.6 after, and 443 calls were answered in place of 302.

**The rehearsal: the pass mark is met with 64 designs open, in every setting, in 1 GiB of memory too. With 8 open it
is at the edge: met once and not met once.** The test machine has four cores of two threads each. "Held to the box"
is four processors, one on each core, with the other thread of each core busy with something else for six tenths of
the time: the first `propagate_from` on the largest design as it is made, on one thread, then takes 4.2 to 5.0
seconds, where on flo2.io's box it took 3.8 to 4.3 on the largest real one (above). Each run is ten minutes and some
12,400 calls, on designs made afresh, with no other job running on the machine. Times are in seconds, and each is
the 95% of that tool's calls over every design, from the first try to the answer.

| | The numbers the documents start from, the whole test machine | The same, held to the box | 64 designs open in 1 GiB, held to the box | 8 designs open in 1 GiB, held to the box | The same 8, four connections to each design |
|---|---:|---:|---:|---:|---:|
| Memory allowed | no cap | 6 GiB | 1 GiB | 1 GiB | 1 GiB |
| Finished answers kept for | 60 s | 60 s | none | none | none |
| The machine's load just before (the last run's own but for the first) | 2.9 | 1.6 | 7.7 | 4.7 | 5.4 |
| `get_node`, 1 second | 0.003 | 0.004 | 0.004 | 0.132 | 0.085 |
| `search_design`, 1 second | 0.018 | 0.026 | 0.058 | 0.298 | 0.102 |
| `add_change_event`, 1 second | 0.014 | 0.014 | 0.012 | 0.146 | 0.086 |
| `replace_text`, 1 second | 0.015 | 0.014 | 0.015 | 0.195 | 0.078 |
| `add_capability`, 1 second | 0.041 | 0.053 | 0.131 | 0.414 | 0.089 |
| `detect_gaps`, 5 seconds | 0.652 | 1.327 | 0.956 | 1.764 | 0.771 |
| `propagate_from`, 5 seconds | 2.029 | 3.614 | 3.003 | **5.094** | 0.561 |
| `loop_status`, 5 seconds | 1.245 | 1.914 | 2.075 | 2.612 | 0.800 |
| Calls with a limit that were within it | 100.0% | 100.0% | 99.9% | 99.2% | 99.8% |
| Every call, 95% | 0.054 | 0.071 | 0.106 | 0.300 | 0.102 |
| Refused | 0 | 0 | 0 | 0 | 0 |
| Told "busy", and answered when tried again | 0 | 0 | 0 | 36 of 36 | 17 of 17 |
| Memory at its highest, as docker shows it: what is counted, less the files' pages not lately used | 548 MiB | 710 MiB | 681 MiB | 675 MiB | 355 MiB |
| Processors used, in the middle | 1.0 | 1.2 | 1.1 | 1.7 | 1.0 |
| Designs opened in the ten minutes | 25 | 25 | 25 | 5,353 | 8,263 |
| Records and links written, and not there at the end | 8,842 and 0 | 8,835 and 0 | 8,926 and 0 | 8,926 and 0 | 8,798 and 0 |
| **The pass mark** | **met** | **met** | **met** | **not met; met once before** | **met** |

What the table does not say by itself:

- **On the largest design alone**, for whose size the limits were given, every limit holds with 64 open:
  `propagate_from`'s 95% there is 2.3, 4.4 and 3.4 seconds in the first three settings.
- **Eight designs open for twenty-five in use saves no memory and costs a great deal.** A design is closed to make
  room and opened again nine times a second, and what is worked out once for an open design, the centrality measure
  first, is worked out again. Reads take 13 milliseconds in the middle where they took one, half as many processors
  again are used, and one call in 340 is told "busy" because every open design is answering at that moment; each was
  answered when tried again after the 5 seconds it was told. 157 of `propagate_from`'s 166 calls were within the 5
  seconds, one too few; in an earlier run of the same calls, on the build before the last change, 162 were.
- **The memory cap stopped nothing.** With 8 open the container's count reached the 1 GiB, all but 675 MiB of it the
  files' pages, which the system lets go of when they are wanted; with 64 open it did not reach it.
- **The designs still answer.** After a minute of load each of the 25 was asked the key reads (section 6), the
  program was stopped and started, and each was asked again: the data was whole and every answer agreed, in all 25.
- **Real use is far below this load** (section 12: 3 callers in an hour at most, and never 20 calls in a second).

**Whole exports in a burst, and how long an answer is kept.** The protocol library keeps each finished answer for 60
seconds. Twelve exports of the largest design within ten seconds then take 1.8 GiB, and a container of 1 GiB is
ended for memory after four; with none kept, all twelve are answered in 500 MiB. A shorter time does not help, since
a burst is over sooner. The figures, and what a client that comes back for a lost answer is given, are in [detailed
design 13](detailed-design/13-host.md), "Sessions and the protocol library". The load itself holds 14 exports, and
with the answers kept it went through in 1 GiB with 891 MiB at the highest, where without them it was 761 on the
same build.

**The limits this argues for**, each with the number behind it. They are put forward for the owner, and the run on
flo2.io's box is what sets them: on 2026-12-24 it bore out the first and the third, and the fourth and fifth as it was run
with. No default is changed here but the last, which alters no answer.

| Limit | Now | Put forward | Why |
|---|---|---|---|
| Designs open at once | 64 | 64, in a container of 1 GiB too, where 8 was planned | 25 open at once, the largest among them, took 681 MiB at the highest and met the mark; 8 open took 675 and did not. A design open and not in use takes about 2 MiB, one whose loop has been read up to 66 |
| An unused design is closed after | 15 minutes | 15 minutes | the load leaves no design unused, so it does not test this. What it costs either way is small: 2 MiB for a design left open, and a twentieth of a second to open the largest again |
| Calls answered at once | 128 | 128 | 5 to 9 were in flight at most with 64 open and 20 with 8, and none waited for room. It is a guard, and nothing here asks for another |
| Memory the stores share | 128 MiB | 128 MiB | with 256 the same load was no faster, within the spread between runs, and what was used stayed under 128 either way |
| How long a finished answer is kept | 60 seconds | none behind flo2.io's gateway (`--replies-kept 0`); 60 seconds unless set | above. The gateway never asks for an answer again |
| Whether each commit is forced onto the disk ([detailed design 1](detailed-design/01-store.md), choice C3) | forced | forced | it costs a write some milliseconds: `add_change_event`'s 95% was 14 milliseconds forced and 7 left to the system, `replace_text`'s 14 and 9, against a limit of 1 second |
| "Get many" (choice C7) | kept | dropped, if flo2.io's box shows no gain either | read one by one in its place, the same load was no slower: `detect_gaps`'s 95% was 0.75 seconds and 0.71 with it, `loop_status`'s 1.29 and 1.18, and alone 0.56 and 0.56, 1.03 and 1.05 |
| What a write buffer takes at a time (choice C6) | 512 KiB until this step | 64 KiB, set | cause 1 above |

**What the rehearsal does not say.**

- **Nothing of flo2.io's box itself**: its disk, its neighbours, and how its four processors share their cores. The
  runs made there are at the head of this part.
- **What the real largest design asks of the checks.** The made-up one is its size in records, links and bytes, and
  gives them less to find: before this step `detect_gaps` took 1.1 seconds on it on the test machine, where the real
  one took 3.2 to 4.2 on the box. Half of that time is gone since (cause 5), and the box's own times on the real
  design are still to be taken again, `loop_status`'s first of all.
- **1,000 callers**, which the check of the requirement reports and does not promise, were not tried.

## 6. The acceptance suite, and what reflow2's tests offer it

Decided by the owner on 2026-12-22: flo2-core is accepted on reflow2 0.105.0's **recorded replies**. Calls are made
on reflow2 0.105.0 itself, its answers are kept in this repository, and flo2-core answers the same calls on the same
designs, made as a client makes them. This replaces the decision of 2026-12-02, that reflow2's server tests be
restated through the protocol: what those tests ask is among the recorded calls. Built on 2026-12-22 (build 8, step
7). What the owner accepts from is [one list of every difference](differences-from-reflow2.md).

**The recorded calls.** reflow2 0.105.0's answers to 9,694 calls of the 76 kept tools, 1,475 of them refusals, are
in `crates/tools/tests/captured/` and `crates/host/tests/captured/`. Every tool has at least 12, and each both
answers and refuses. They are on made-up designs only. Beside the captures each build made for its tools, this step
added three:

- `thin_tools.json`, 837 calls: the ordinary use, each argument that changes the answer, an empty design and the
  refusals of the tools that had few; and for all 76 what is said of arguments of the wrong type, of values outside
  their lists and of items with nothing in them.
- `reflow2s_own_tests.json`, 4,104 calls: the ones reflow2's own server tests make. Each test function was read from
  reflow2's source and followed, call by call, on reflow2 0.105.0. Where a test calls a tool flo2-core does not
  keep, the design is exported and the calls after it are kept on that export.
- `schemas_words.json`, 43 calls: what `describe_schema` says of each type whose descriptions flo2-core says
  otherwise, whole and held to a size.

Step 9 added `key_reads.json`, 114 calls, the key reads (below).

**A statistical test in one block** was added on 2026-12-25, when `add_verification` began to take one:
`statistical_tests.json`, 403 calls on 28 designs, made by `tools/reflow2-tests/statistical_tests.py`. 20 designs follow
the tests of reflow2's four files on the block; eight are made up, for each way a block is refused, what a second record
does to what the first stored, each thing the level can come from, and a level that is withdrawn. After every block that is taken, the check and
each assumption written for it are read back with their links, so the pass compares what was stored as well as what
the write said.

**A step of an argument written whole** was added the same day, when `add_inference` was served: `steps_written.json`,
1,443 calls on 93 designs, made by `tools/reflow2-tests/steps_written.py`. It follows reflow2's own tests that write a
step, and adds a design for each way a step is refused. 336 of the calls write one, 116 of them refused; after a step the
claim it is for is read again, so the pass compares what the reply says of the claim and what the design then says.

**The answers on lines of reasoning.** `crates/tools/tests/captured/reasoning/` holds what reflow2 0.105.0 answered
on 133 designs, kept on 2026-12-24 before flo2-core judges any reasoning: 58 made up for a rule or two each, one of
them with no reasoning in it, and 75 that reflow2's own server tests build. For each design: what `get_node` works
out of every record that takes part, and the whole answers of `loop_status`, `detect_gaps`, `detect_defects`,
`graph_report`, `closure_report`, `reasoning_report` and `propagate_from`, the last from each premise (from a few of
them on two designs of very many). `index.json` names each design with the rules it is there for.
`tools/reflow2-tests/lines_of_reasoning.py` makes the files. `count_reasoning.py` beside it counts how many answers
hold each value a worked-out field can take, and fails when a value is in none and no reason is given. The
evaluator's own tests read them (detailed design 7, "How a line of reasoning reads"), and since 2026-12-24
`crates/tools/tests/reflow2_reasoning.rs` asks the seven of these tools that are served again, each through its own
handler, and compares 3,162 replies whole. 67 differ, each named there with the owner's word it comes from; the 38
that come from the rule of delivery alone are asked again of the design with every link saying that it covers the
whole, where they are reflow2's, but for one that counts the links that say a part.
`captured/reasoning/read_back.json` holds the 545 calls of `reasoning_report` it answered on 61 of those designs on
2026-12-25: every way of asking for a part, a page or a size, and the refusals, with five orders of a prediction and
its result; `crates/tools/tests/reasoning_read_back.rs` compares them whole, and `reasoning_read_back.py` makes it.

**What a write says is what the next read says** (2026-12-25, the owner's word). It is held without reflow2: after each
write whose reply says how a record reads, `get_node`, and `reasoning_report` for a claim, are asked of that record and
must say the same (`crates/tools/tests/shared/next_read.rs`). `crates/tools/tests/a_reply_is_the_next_read.rs` does so
on every captured design whose writes say such a thing, and `crates/host/tests/a_reply_is_the_next_read.rs` on the program,
over its input and output and hosted, with a hub whose steps rest on its other designs. Four faults of reflow2's were
found so and are not copied; each reply that differs is a row of `answered_otherwise.json`, or is named in
`reflow2_premises_elsewhere.rs`.

**The answers on a premise another design holds.** `crates/host/tests/captured/premises_elsewhere.json` holds five
made-up designs and the 185 calls reflow2 0.105.0 answered on them, as the members of a hub, with no gateway, and on
a person's own machine (2026-12-25; 14 of them of `reasoning_report` and ten of `add_inference`).
`tools/reflow2-tests/premises_elsewhere.py` makes it.

`tools/reflow2-tests/` holds the programs that made them, each saying how it is run again.

**The pass.** `crates/host/tests/the_acceptance_pass.rs` makes the calls on the program itself and sets the two
answers side by side: 8,860 calls on 1,456 designs over its input and output, and 8,845 on 1,455 hosted over HTTP
behind a stand-in for the trusted gateway. Each design is set up by importing the document reflow2 answered on.
Hosted, reflow2 itself answers some calls otherwise, so it was asked all of them again hosted the same way, and 978
answers that differ are kept and compared there (`served_for_others.json`). The calls on a hub and on designs that
pin others are made on the program by `reflow2_hub.rs`, `reflow2_hub_walk.rs`,
`reflow2_premises_elsewhere.rs` and `reflow2_local_pins.rs`. 99 calls,
whose pinned designs come and go between one call and the next, are not made there; the pass names them and where
they are made. On four processors the two ways, one after the other, take under three minutes.

**What may differ is said in one place,** `crates/tools/tests/shared/as_here.rs` and the three files of words, added
fields and single calls beside it; the words of the tools' and the schema's descriptions are read from the tables
that say them (`crates/tools/src/list.rs`, `crates/schema/src/said_otherwise.rs`). The pass reads it, and so do the
comparisons of each tool in `crates/tools/tests/`. The comparisons of a hub and of pinned designs
(`crates/host/tests/`) count besides the few differences only they meet, each with its row. Each entry names the row
of [interface 10](interfaces/10-the-tools-as-a-client-sees-them.md), section 8, or the other document that decided
it. Any other difference fails the pass, and so does an entry that no call meets. Of the 54 edits of the schema's
descriptions 53 are met; the one left is in a note no answer of either program gives, and the pass names it.

One difference is in the recorded replies all over, and is read as one: since 2026-12-23 flo2-core calls itself
flo2-core where reflow2's sentence says reflow2 of the program that answers. The replies stay as recorded. Each such
sentence is held by its words, reflow2's and flo2-core's, which differ in the name and in nothing else; the list
refuses a pair that differs in more. A sentence that is not listed is compared as reflow2 gave it.
`crates/tools/tests/its_own_name.rs` shows that this can fail: in every recorded refusal that names reflow2, one name
at a time is put the other way round, and one character more is added, and each is reported.

The faults of reflow2 that are not copied since the same day are read as named differences too, each only where it is
met: what an import kept is taken off a reply only where reflow2's own reply says the import replaced something, and
must be there then. `crates/tools/tests/the_faults_not_copied.rs` shows that each can still fail.

A finding of a defect that does not say whether its cause was looked for is refused (since 2026-12-28; interface 10,
section 8). Where reflow2's own tests write one and go on from it, the pass sends the call with the answer that nobody
looked, or, for one that names a cause, that it was looked for. It takes that answer off the replies that show it, by
the rule "a cause is said looked for, or not". A recorded call that ends there is sent as it was, and its refusal is a
row of `answered_otherwise.json`.

A design taken in from a file in its own folder and then written to reads as ahead of that file (since 2026-12-29; interface
10, section 11, `exported_file`). The rule "the exported file is behind the design" takes that off a reply only where nothing
else of flo2-core's makes `clean` false. `the_faults_not_copied.rs` shows that it can still fail.

A link that does not say how much of a requirement it covers is read by one rule, "a part is not read as the whole"
(since 2026-12-23; interface 10, section 8). It is met in 62 of the recorded replies, in each of the two ways, and reads a
report otherwise only of the requirements that report itself says wait, or by counts that must add up to reflow2's own. On
two designs, where an increment is closed with such an item unanswered for, the pass first says what a person would be
asked to say (`SAID_FIRST`), since every later call would otherwise be on another design. `a_part_and_the_whole.rs` shows
that the rule can still fail, and each fix was undone once and seen to fail its tests. **And the reports are asked a third
time**, 228 calls on the 56 designs that hold such links and are asked a report, with each of those 100 links saying that
it covers all: the rule is then met nowhere, and every reply is reflow2's but for the differences that stood before and
one that no link says anything of: a function marked `planned` whose part is built is asked about (since 2026-12-28), by
a rule of its own, "a planned function is asked about". One recorded design holds such a function.

**The key reads.** The questions a design must always answer are named in one place, `tools/key-reads/reads.json`,
each with what it shows and why it is there (build 8, step 9, on 2026-12-23; the owner's choice of 2026-12-17).
There are 22, of 17 tools: which design it is; the whole of it, with its times; the records of each type; a record
with its links; what is found by its words; what is open; what is owed, by all and by one person; where it stands,
as data and as a page; whether it closes; what to settle next; what was asked; what a change reaches; what an
increment and a release delivered; what rests on a patch; which choices are in doubt; what a change made untrue; and
the designs it stands on. The other seven reading tools are named there with why: six answer from the program, or
from what the caller sends, and not from the design, and `reasoning_report` reads each claim as `get_node` does,
which is asked. The calls are chosen from the design's own records, so the one list serves any design.

- *Of reflow2.* The list was asked of reflow2 0.105.0 on a made-up design with a record of each of the 28 types and a
  link of each of the 71 (`tools/reflow2-tests/the_key_reads.py`), and the pass above holds flo2-core to its answers.
  One read is flo2-core's alone, the export with the two times reflow2 does not keep. A list that is changed and not
  asked of reflow2 again fails, and so does a reading tool that is neither asked nor left out with why.
- *Before and after a design is carried.* The same list is asked of a design and of the same design restored from a
  copy made on SIGUSR1 while writes went on, imported from its export, and served by a second start of the program
  (`crates/host/tests/the_key_reads.rs`). The asking and the comparing are the script an operator runs,
  `tools/key-reads/key_reads.py` ([detailed design 13](detailed-design/13-host.md), section 3). It says apart
  whether the data is whole, whether what came in is valid, and whether the answers agree.
- *What is rightly otherwise* is on the same list, by the way the design was carried, and any other difference fails:

  | After | What is otherwise, beside the program's own counts and clock |
  |---|---|
  | a second start | nothing |
  | a copy restored | a search's scores, and so the order of its hits: the text index is built again. Which records are found is held |
  | an export with its times, imported | the same, and the design's name, which the new folder gives it |
  | an export without its times, imported | the same, and what is told by times: when records were made and changed, the order of the open increments and what moved them last, and what stands unanswered |

**reflow2's own server tests, sorted.** They were counted again on 2026-12-22 for the 74, and on 2026-12-25 for the
76, by a program that reads each test function and the helpers of its file it calls
(`tools/reflow2-tests/count.py`). The count of 2026-12-02 was of words, for the 66 tools kept then.

| Counted | 2026-12-02, for 66 tools | 2026-12-25, for 76 |
|---|---|---|
| Test functions in the server crate | about 1,600 | 1,600 |
| Of those, tests that call at least one tool | 998 | 1,390 |
| Of those, tests that call at least one kept tool | 924 | 1,063 |
| Of these, tests that call only kept tools | 365 | 231 |

`crates/host/tests/reflow2-0.105.0/server-tests.tsv` names each of the 1,063 once, with what holds it here:

| Sorted | Tests | What holds it |
|---|---|---|
| Covered | 762 | 551 by recorded calls, the rest by a test of flo2-core |
| A named difference | 299 | the row of interface 10, section 8, or the document that names it. Most ask a tool that is not kept |
| Not covered | 2 | neither asserts anything a client sees: one is of a build of reflow2 with no storage on disk, one is a measurement that is not run with the others |

`crates/host/tests/reflow2s_tests_are_sorted.rs` holds that every capture, test, row and sentence the list points to
is there. What reflow2's tests ask that no recorded call can hold is asked in
`crates/host/tests/as_reflow2s_tests_ask.rs`: calls and replies of more than 16 MiB, that no refused call changes
the design, that nobody's signature is written but the caller's, and who is told that a decision is a question for
the owner.

**What the comparison found.** Four answers differ and no document had named it. They are the owner's to say, and
are in [the list of differences](differences-from-reflow2.md).

## 7. Not yet defined, and the owner's to say

A check cannot be finished until these are said. None is assumed here.

**Decided on 2026-12-02, and no longer open.** The owner was given a recommendation on each and took it.

- **Hints for what to call next are kept** (about 58 tests of kept tools touch them). They are read off the finished
  reply, as in reflow2 (decided on 2026-12-19; [detailed design 11](detailed-design/11-tools.md)).
- **Lessons are not added to tool descriptions, to start** (about 11 tests become named differences). A tool
  list fixed at build cannot carry them (interface 10).
- **The notice of removal is not built until there is something to remove**, and is built before the first
  removal (about 11 tests are named differences until then).
- **Tool descriptions are taken word for word, to start** (interface 10).
- **What "100 people at once" means as a load** (section 5).
- **Hosted, `export_graph` refuses a path** (interface 11).
- **What "done" means for the design.** Every requirement and every outward interface (10, 11 and 12) has a
  passing check, and any exception is set aside by a decision that names it and says why. No share is set. It
  completes what the owner said earlier: what is handed over, and that done means the agreed tools pass, the
  speed limits are met and someone new can explain it from the one page.
- **The lines marked "Proposed:" in the interface documents** are accepted as written. Each document now lists
  them as decided.
- **The nine findings no document answered** are each ruled on (section 8).

**Decided on 2026-12-03.** The owner was given a recommendation on each and took it.

- **The reasoning evaluator is carried since 2026-12-24** ([the reasoning rules](reasoning-rules.md), section 5).
  From 2026-12-03 until then it was not, and a test that asserts how a record reads, what a write refuted, a gap
  about reasoning, the reasoning figures of `loop_status`, or a statistical test read from a kept record was a named
  difference. Each of those was read again: it is covered, or it names what is still not here (the map of a proof
  search and a round of one). `crates/tools/tests/reflow2_reasoning.rs` asks every tool of the 133 captured designs
  that is served again, and compares each reply whole.
- **A design's lessons are delivered with `get_skill` and with `describe_schema` asked about one tool**
  (interface 10). Of the about 11 tests on lessons, those that look at the tool list stay named differences and
  the others are restated; which is which is read when they are brought over.
- **The usage file is left out, to start, and the hints' "say it once" memory is kept in the running program**
  (interface 7, section 8). About 8 tests become named differences. On every write reflow2 reads the usage
  file's tail to learn which of six end-of-batch hints it has already offered this caller, and holds those back
  until the batch ends (25 calls or 15 minutes). Here that memory is a table in the running program, for each
  design and each caller's seat. A restart forgets it, so a hint may be offered a second time; a caller that
  sends no seat is offered each hint each time. Two cases are new: a hint offered once to a seat is held back on
  that seat's next write, and a caller with no seat is offered it again. (Changed on 2026-12-05,
  [detailed design 12](detailed-design/12-callpath.md), choice P3: a caller that sends no seat is remembered by its
  connection, as reflow2 remembers one session; only one that makes each call on a new connection is offered
  each hint each time.)
- **Where the kept reasoning parts sit** (interface 4, section 9): the note on a read is registered for every
  record type, and the kept parts sit in two existing units of `kinds`, with no unit of their own.
- **Each tool's share of the 100-at-once load is its share of real use**, counted from flo2.io's call log
  (section 5). The logs were read on the owner's word, by counts only (section 12).
- **Every design is moved from the shell, by a path** (interface 11, section 8), the smaller ones too. Who runs
  it on the host is left until there is a program to import into.

**Decided later on 2026-12-03.** The owner was again given a recommendation on each and took it.

- **The 100-at-once load uses the measured split of reads and writes**, 43% and 57%, in place of 80% and 20%
  (section 5).
- **A tool whose share comes to less than one call in the run is called once** (section 5).
- **The run of the load starts from what flo2.io uses today**: 64 open designs, and 15 minutes unused
  (section 5). The lasting limits are set from the run.
- **`callpath` holds the table of hints already offered** (interface 7, section 8). An entry is dropped when
  its batch ends, and the table has a fixed largest size. The size was set on 2026-12-05
  ([detailed design 12](detailed-design/12-callpath.md), choice P2): at most 4,096 entries, an entry unused for 15
  minutes dropped, and the one used longest ago first when the table is full.
- **How a call across a hub's members stands to the limit on open designs is left open** until `hub` is
  designed in detail (section 12).
- **Neither outward call interface asks for proof of identity or encryption of its own** (interfaces 10 and
  12). A requirement was added with it: hosted, only the gateway can reach flo2-core's port (section 2, row 14).
- **Four more interface documents are written**, 13 to 16, each with a check set (section 4).

**Decided on 2026-12-04.** Five points were put to the owner, each with a recommendation, and he took each.

- **`hub` keeps `exchange`**, for the content fingerprint of a design's export, which is how it tells whether
  a pinned design has moved (interface 8, section 8; interface 11, section 1).
- **`hub` makes its records through the kind's constructor**, and what it asks of `views` is left until `hub`
  is designed in detail (interfaces 13 and 14).
- **`tools` hands the opening instructions on to `callpath`**, and where a finding's steps are checked against
  the skill names is left until `record_finding` is brought over (interface 16).
- **Hosted, `host` listens only on the machine's own loopback address unless the operator names another**
  (section 2, row 14; interface 12). This is what answers the requirement of row 14.
- **The design's warning that every path between modules runs through `tools` is acknowledged as intended.**
  The modules are linked into one program, so `tools` is not a point where a running system fails. It is the
  module most touched by any change, and that is watched as it grows.

**About speed and load**

- **How many designs may be open at once, and when an unused one is closed.** The run of the load starts from 64
  designs and 15 minutes; the lasting limits are set from what the run shows.
- **How a call across a hub's members stands to the limit on open designs** (section 12).
- **Which of the owner's stored designs is the largest**, for the stress case. It is looked up, by counts only.
- **A pass mark for the stress case**, if there is to be one.
- **Limits for the seventeen tools that joined.**
- **The time and memory limits for importing 10,000 records** (interface 11).
- **The fixed numbers for "reads do not grow"**, set when the first module is built.

**About the import measurement**

The export and check of every flo2.io design was run on 2026-12-02, and the two points it raised were decided the
same day (section 10). Still open:

- **Whether an imported record is credited to the caller** (interface 11). It can be settled by importing a file
  into reflow2 0.105.0 itself and reading the result.

**About the record**

- **How a program in the repository reads the design**, which is held on flo2.io, for the check that every changed
  file has its change record.
- **The points each interface document still lists as not decided.** They are in the documents and are not
  repeated here.

## 8. The findings of the step-back look, and what answers each

This is the check for requirement 12. Each finding of [reflow2 as found](reflow2-as-found.md)
is set beside the rule of the [module list](modules.md) or the row of an interface document that answers it.
"Interface 3, row 4" means the fourth row of that document's table "Different from reflow2 0.105.0". A plain
"rule 5" is a rule of the module list.

**Two readings.** The first was made on 2026-12-02, before any code, by the agent that also wrote the module list and
the interface documents. The second was made on 2026-12-24 by another agent, which had written none of them, against
the documents and the code as they were then. With it the status of 14 rows changed and the words of 22 more,
and what it found was checked in the code before it was written here. Two rows had said what was not so: that a
handler returns its hints as data (row 31), and that a search hit's links are not read type by type (row 65).

"Answered" means a document says what flo2-core does about the finding and, where the code can show it, that the code
does it.

On 2026-12-02 the owner ruled on the nine findings that no document answered. Each row says what was ruled, and
the list after the tables gathers them.

| Status | What it means | Rows |
|---|---|---|
| Answered | a rule or a row says what flo2-core does about it | 72 |
| Kept | reflow2's way is kept as found | 11 |
| In part | the structure is answered, and a number or a choice is still open | 2 |
| To be measured | the owner ruled that it is measured, and when | 0 |
| Set aside | the owner set it aside, with the reason | 1 |
| Not answered | no document speaks to it | 0 |
| No answer needed | a fact that calls for none | 1 |
| | | **87** |

Section 8 of reflow2 as found gathers obstacles that its earlier sections describe, so some rows there point back
to an earlier row.

### Section 1: layout

| # | Finding | What answers it | Status |
|---|---|---|---|
| 1 | Two crates and nothing else | Rule 1: fourteen crates, one for each module (thirteen until 2026-12-14) | Answered |
| 2 | `DesignGraph` owns 69% of the library's lines: storage, constructors, every analysis and every report | Rule 2. Interface 3, rows 1 and 2: `graph` holds records and links only, and a tool is handed a view or a batch. Interface 2, row 1. Interface 6, row 1 | Answered |
| 3 | `ReflowService` owns all 200 tools, and more than half of its largest file is request types | Rule 2. The `tools` entry: one handler for each tool, grouped by family. Interface 7, row 1; interface 8, row 1; interface 9, row 1 | Answered |
| 4 | 59 of 124 library files call each other in one cycle | Rule 1: the build refuses a cycle between crates, so none is possible between modules. Inside a module nothing forbids one, and there are some: the largest is in `tools`, where `served.rs` names every handler and the handlers use a type of `served.rs`, and it holds most of that module's files. It is taken up when `tools` is made testable alone | In part |
| 5 | In the server, the service, the many-designs host, the proxy and the two reduced start-up surfaces are in one cycle | Rule 1, with `host`, `callpath`, `tools` and `hub` as separate crates. The ways to start were decided on 2026-12-05 and are built; a holder process on a person's own machine takes the place of the shared server and the proxy, and there are no reduced surfaces | Answered |
| 6 | The store is nearly a clean lower layer, with two references upward | The `store` entry: it uses nothing. Interface 1, row 6: `store` neither checks the schema nor stamps times | Answered |
| 7 | The graph algorithms refer to nothing outside their own folder | Ruled on 2026-12-02. The finding of communities lands in `checks`, with the report that uses it; the centrality measure becomes a derived result in `views` (the `checks` and `views` entries of the module list; interface 6, section 8) | Answered |

### Section 2: how a design is stored and opened

| # | Finding | What answers it | Status |
|---|---|---|---|
| 8 | The store is one seam of six operations, with two implementations | The `store` entry and interface 1 | Kept |
| 9 | Six key spaces, one of them unused | Interface 1, row 9: the key spaces are named by `graph` when the store opens, eight of them, each used | Answered |
| 10 | A link's properties are written three times | Interface 3, row 7. Decided on 2026-12-05 (choice G1): a link's properties are written once, and the two copies by its ends hold keys only ([detailed design 3](detailed-design/03-graph.md)) | Answered |
| 11 | Property maps are stored as MessagePack, and only text, whole-number and true-or-false values are indexed | Ruled on 2026-12-02: reflow2's way is kept, and changed only if a measurement asks. Interface 2, section 7, and interface 3, section 7, say so | Kept |
| 12 | The schema is 11 files, 28 record types and 71 link types; every write is checked; a property the schema does not name is accepted and reported | The `schema` entry and interface 2 | Kept |
| 13 | The text index sits beside the store, cannot join a batch, and is trusted only by a marker written at close; without it the index is rebuilt by a full scan | Interface 5, rows 3 and 4: the index follows behind from the list of changes, and lists not yet confirmed are replayed. Interface 1, row 10 | Answered |
| 14 | Opening a design scans every record once and every link twice, and repairs paired links | Rule 6. The `graph` entry: which type an id has is a key written with the record. Interface 3, row 4. Interface 11, row 3: the conversions are done once, at import | Answered |
| 15 | Any write throws away every derived result, and the next call rebuilds it by a full scan | Rule 4. Interface 5, rows 1 and 2: the counts, the withdrawn set and the chained ids are moved forward by each commit, and the network and its centrality are kept where a commit leaves the network as it was. What the gap and defect checks found is dropped at every commit and worked out again when next asked for (interface 6, section 8), which is within its limits under the load of 100 callers: 95% of `detect_gaps` in 0.74 s and of `loop_status` in 1.55 s, against 5 s | Answered |
| 16 | One lock for each design; a write holds it for its whole call, and one long read holds off every writer | Rule 5. Interface 1, row 4; interface 3, row 3; interface 6, row 2; interface 11, row 4 | Answered |
| 17 | Each write call is one batch, whole or not at all | Rule 5. Interface 1, row 5 | Kept |
| 18 | Handlers do their work on the server's ordinary worker threads; only opening a design and taking a checkpoint are moved off them | The lock is answered by rule 5. Every call, hosted or not, does its work on threads kept for work that blocks, never on the server's ordinary worker threads (`crates/host/src/door.rs`, `crates/host/src/local.rs`; [detailed design 13](detailed-design/13-host.md)) | Answered |

### Section 3: the path of a call

| # | Finding | What answers it | Status |
|---|---|---|---|
| 19 | The steps around a call are parts of one function | Rule 7. The `callpath` entry. Interface 7, row 3 | Answered |
| 20 | A call made through the tool that calls another tool is rewritten first | Interface 10, row 1: there is no such tool, and all 76 are listed | Answered |
| 21 | The reply's shape is chosen by the client's name, and for a client the server does not recognise the content is serialised twice | Interface 10, row 5: one shape for every client. Held on 2026-12-20 over the program's input and output with four client names reflow2 0.105.0 shapes three ways (`crates/host/tests/over_stdio.rs::the_reply_has_one_shape_whatever_name_the_client_gives`) | Answered |
| 22 | A call is routed to another design of a hub when asked | The `hub` entry. Interface 8, rows 1 and 3. Built on 2026-12-22 (build 8, step 1): the finder a member is reached by; (step 2): a pinned design read through it, and the pinned designs a search did not look in named; (step 3): where a call on a hub is aimed, and the replies put together; (step 4): a change's spread carried from one design of it into the others; (step 12): on a person's own machine, a read aimed at a design another pins, from its export | Answered |
| 23 | The arguments are checked against the tool's published schema | Interface 7, stage 2 | Kept |
| 24 | The arguments are copied and walked several times: for the schema check, once for each of 12 removal-notice entries, and to look for references to other designs | Ruled on 2026-12-02. Interface 7, rule 11: each stage reads the arguments once, checked with a counter. The notice of removal is not built to start, so its twelve passes are not made | Answered |
| 25 | On a write, hidden characters are cleaned out and the echo setting is taken out | Interface 7, stage 3. The cleaned-text note is kept, and `echo` stays an argument of every writing tool (interface 10) | Kept |
| 26 | The acting agent is found by scanning every contributor record under the design's lock, on every call | Interface 9, row 3, and interface 7, row 5. Decided on 2026-12-02: it is taken only when the call or the gateway names it, and the guess is dropped | Answered |
| 27 | A write takes the lock two more times for its permission checks | Rule 5: the checks read a view. Interface 7, stage 4 | Answered |
| 28 | Refusals are answered: unknown tool, bad arguments, unknown writer | Interface 7, section 6, and interface 10 | Kept |
| 29 | A write's batch is committed or dropped after the handler | Interface 7, stage 7 | Kept |
| 30 | After a burst of writes the whole design is exported to a file again and hashed | Interface 11, row 5: not to start, decided on 2026-12-02 | Answered |
| 31 | The reply is walked once to collect hints and serialised again to measure it | Kept as reflow2 has it, decided on 2026-12-19: the finished reply is walked once to find the hints, so a hint cannot disagree with the sentence it is read from, and measured where hints are offered ([detailed design 11](detailed-design/11-tools.md)). The plan of 2026-12-02, that a handler hands its hints back as data, was not built | Kept |
| 32 | The usage file is opened, appended to and closed on the worker thread on every call, and each write reads its tail again | Decided on 2026-12-03: there is no usage file, to start, so nothing is opened or read on a call. The memory of hints already offered is a table in the running program, for each design and each caller's seat (interface 7, section 8) | Answered |
| 33 | A write's reply is cut down to a receipt | Kept, decided on 2026-12-02 (interface 10) | Kept |
| 34 | Hints, cleaned-text notes and any notice of removal are attached to the reply | The cleaned-text note and hints are kept. The notice of removal is not built until there is something to remove. Decided on 2026-12-03: the memory that holds back a hint already offered is kept in the running program, for each design and each caller's seat (section 7). The hints offered, read off the replies as served for every captured call, name only tools on the list (2026-12-20, `crates/host/tests/the_served_list.rs::the_hints_offered_as_served_name_only_tools_on_the_list`) | Answered |
| 35 | Listing the tools takes the lock, scans every recorded lesson and decorates all 200 tools | Interface 7, row 7, and interface 10, row 2: the tool list is fixed when the program is built. Decided on 2026-12-02: lessons are not added to descriptions, to start. Decided on 2026-12-03: a design's lessons are delivered with `get_skill` and with `describe_schema` asked about one tool | Answered |
| 36 | Over HTTP a request passes a shutdown tracker, the probes, a host-name check, a sign-in check, a size limit and a router | Interface 12, section 5. Sign-in is by the trusted gateway only, decided on 2026-12-02. Built on 2026-12-21 (build 7, step 3): the probes, the host names, the size, the address, the room for calls at once, then the open, each with reflow2's status and words, the size before any design is opened, and nothing opened for a request any layer refuses (`crates/host/tests/over_http.rs::the_probes_answer_first_as_reflow2_answers_them_whatever_host_is_named`, `crates/host/tests/over_http.rs::a_host_not_listed_no_host_an_over_size_request_and_a_bad_id_are_refused_before_any_design_is_opened`, and with the store's count of opens `crates/host/src/door.rs::tests::each_layer_answers_in_order_and_nothing_is_opened_before_the_address_and_the_room`). The shutdown tracker since 2026-12-21 (build 7, step 8), as reflow2's `drain.rs`: every request but a GET is counted until its answer has been sent, and at a stop the requests in progress are let finish within the grace, then every call still running is stopped and every design closed within 2 seconds, and a second signal ends the program with 1 (`crates/host/tests/over_http.rs::a_call_running_at_the_stop_is_answered_no_new_connection_is_taken_and_the_program_ends_with_0`, `crates/host/tests/over_http.rs::a_call_still_running_when_the_grace_runs_out_is_stopped_writes_nothing_and_its_design_is_closed`, `crates/host/tests/over_http.rs::a_second_signal_ends_the_program_at_once_with_1`) | Answered |
| 37 | Each open design has its own service and its own sessions | Interface 8, row 4; interface 9, row 2; interface 12, row 1. Settled on 2026-12-21 and built in build 7, step 3: one service and one table of sessions, each session known only at the design address it was opened at, so its id at another address is answered 404 as reflow2 answers it (`crates/host/tests/over_http.rs::a_session_is_known_only_at_the_design_address_it_was_opened_at`); after an import gives a design a new id, its old address answers until the design closes, as in reflow2 (`crates/host/tests/over_http.rs::after_an_import_gives_a_design_a_new_id_the_old_address_answers_until_the_design_closes`) | Answered |
| 38 | At most 8 designs are open at once, an unused one closes after 15 minutes, and a newcomer is told to retry when all are busy | Interface 12, section 6, and its rule 4: "try again" is told apart from "no such design". The load of 100 callers on flo2.io's box met its mark with 64 open on 2026-12-24, and was stopped with 8 (section 5); it leaves no design unused, so the 15 minutes were not tested by it. Built on 2026-12-21 (build 7, step 2): 64 designs open at once to start, the least recently used with no hold closed to make room, an unused one closed after 15 minutes, a design held until each reply it is giving has been handed back, and, when every open design is held, 503 with a wait of 5 seconds, which succeeds when sent again; an id the folder does not hold is 404 (`crates/host/tests/over_http.rs`; [detailed design 13](detailed-design/13-host.md), section 3) | Answered |
| 39 | No limit on connections or on calls in flight, and no time limit on a call in general | The `host` entry: it limits calls in flight. Every call has a stop signal (interfaces 9 and 12), raised when the client cancels the call or its connection closes since 2026-12-20, and hosted, when the program stops and the grace has run out, since 2026-12-21 (build 7, step 8, `crates/host/tests/over_http.rs::a_call_still_running_when_the_grace_runs_out_is_stopped_writes_nothing_and_its_design_is_closed`): a cancelled call stops reading and writes nothing, an import and its check included (`crates/host/tests/the_stages.rs::a_cancelled_call_stops_reading_and_writes_nothing`, `crates/host/tests/the_stages.rs::a_cancelled_import_writes_nothing_and_a_cancelled_check_ends`, `crates/host/tests/over_stdio.rs::a_write_the_client_cancels_writes_nothing`). Built on 2026-12-21 (build 7, step 3): hosted, at most `--calls-at-once` requests are answered at once, 128 unless set, a call counted until its reply has been handed back, and a request past it waits up to 5 seconds, then is answered 503 with a wait of 5 seconds (`crates/host/tests/over_http.rs::past_the_calls_at_once_a_request_waits_5_seconds_then_is_told_to_wait_and_is_answered_when_sent_again`). A call's time is limited to 300 seconds (`crates/host/tests/over_http.rs`). On flo2.io's box at most 37 calls were in flight under the load of 100 callers (section 5). Connections are not counted: hosted, only the gateway can reach the port (requirement 14), so how many there are is the gateway's to limit | Answered |
| 40 | State is kept for each session, each design and each process, and in files beside the store | Interface 9, row 5: for each call and each connection in the session, and everything else in the design, but for what is the process's own: the table of hints already offered, the sessions the protocol library keeps, and the records held in memory. A call is answered the same after a hundred calls on its connection as on a new one, apart from the counts (2026-12-20, `crates/host/tests/over_stdio.rs::the_same_call_gives_the_same_reply_after_a_hundred_calls_as_on_a_new_connection`). A claim is in the design, with its seat: one made on one connection is honoured on another that passes the same seat (2026-12-21, `crates/host/tests/the_stages.rs::a_claim_made_on_one_connection_is_honoured_on_another_that_passes_the_same_seat`) | Answered |
| 41 | 57 flags and more than a dozen ways to start | Decided on 2026-12-05 and built: over input and output, hosted over HTTP, and through the holder on a person's own machine ([detailed design 13](detailed-design/13-host.md), choices R7 and R8). Interface 12, row 2 | Answered |

### Section 4: what the starting tools reach

| # | Finding | What answers it | Status |
|---|---|---|---|
| 42 | The 44 starting tools are 22% of the tools and reach 62% to 66% of the library; cutting to the 44 does not by itself make the code small | Rules 2 and 3, and bringing the checks over one at a time, answer the structure. Requirement 4 is checked by the one page being read back. The lines of each module are after the tables (row 83): about 78,600 in all, against about 107,500 in reflow2, counted the same way by the reader of 2026-12-24. No size is set as a pass mark | Answered |
| 43 | Four tools carry half of what is reached | The `checks` entry: each check is its own unit, brought over one at a time against its own tests. Interface 6 | Answered |
| 44 | The constructors and link reviewers that check for near-matches and reasoning carry another 5% | The `kinds` entry. Interface 4, rows 4 and 5 | Answered |
| 45 | Little is shared by everything; the common part is the path around the handler and the basic store path | `callpath` and `store` are each a module of their own | Answered |
| 46 | Which library files the starting tools reach almost entirely, barely, or not at all | The reach was measured for the 44 starting tools. The list is now 66, and the reach of the 22 added tools was not measured: `genesis.rs` was not reached and `genesis` is now a kept tool; `closure.rs` was 7% reached and `closure_report` and `set_closure_criterion` are now kept. Ruled on 2026-12-02: the reach is measured again for all 66 tools before building starts, and the files that come over and the files that stay behind are listed. Run the same day: the 66 reach 67% to 70% of the library, both files come over whole, and every file is listed with its share in [what the 66 tools reach](what-the-66-tools-reach.md) (section 11). The eight tools added on 2026-12-14 were read from source as each was built, and the reach was not run again | Answered |

### Section 5: three couplings

| # | Finding | What answers it | Status |
|---|---|---|---|
| 47 | A plain read computes verdicts | Rule 3. Interface 4, row 2: only the read rules of that record's type run. A verdict about a line of reasoning is worked out by one unit of `checks`, which the handler of the read asks and `kinds` does not (since 2026-12-24); a record that takes part in none costs the question whether it does | Answered |
| 48 | Drawing a link watches for refutations | Interface 4, row 3. The watch is asked of every write, in one place, of the unit of `checks` that reads a line of reasoning, and in a design that holds no contradiction the reasoning is not read (since 2026-12-25; of eight writes from 2026-12-24) | Answered |
| 49 | The plainest write is still wide | Rule 3. The `kinds` entry. Interface 4, row 1. Interface 9, row 3. A write also works out what it leaves unanswered and which open increment it touches, in reads that are bounded and do not grow with the design (`crates/host/tests/reads_do_not_grow.rs`) | Answered |

### Section 6: the skills and the starting tools

| # | Finding | What answers it | Status |
|---|---|---|---|
| 50 | 35 of the 36 skills name a tool outside the starting set, 106 tools in all | The owner kept fourteen skills, sixteen since 2026-12-18, and the tools they need joined; four more, on arguments and proofs, since 2026-12-25. Interface 10, row 3: each text is edited to name only the 74 | Answered |
| 51 | `draw_edges` runs the bodies of 30 typed link tools | The `kinds` unit "typed links and their review". Interface 4, section 7 | Answered |
| 52 | Without the tool that calls any other, a skill that names an outside tool names something that cannot be called | Interface 10, row 3 | Answered |
| 53 | The starting tools can create 9 of the 28 record types | `create_node` and `create_nodes`, the added constructors, and `delete_node`, on the owner's word | Answered |
| 54 | Four starting tools are named by no skill | A fact. All four are kept | No answer needed |

### Section 7: the tests

| # | Finding | What answers it | Status |
|---|---|---|---|
| 55 | The library's tests are written against `DesignGraph`'s methods | They are a source to draw on, not acceptance checks: the acceptance suite is reflow2's recorded replies (section 6, decided on 2026-12-22) | Answered |
| 56 | Most server tests call methods of the service type, not the protocol | Section 6: each tool's recorded replies are compared through the protocol, as a client calls it | Answered |
| 57 | Set-up commonly uses tools outside the starting set | Section 6: a design is set up by importing a prepared file | Answered |
| 58 | `arrival_delta` is named in no server test | Its replies were recorded from reflow2 itself and are compared (`crates/tools/tests/reflow2_closure_and_arrival.rs`) | Answered |

### Section 8: what stands in the way of speed and scale

| # | Finding | What answers it | Status |
|---|---|---|---|
| 59 | One lock for each design, held by a write for its whole call and by long reads | Row 16 | Answered |
| 60 | At most 8 designs open in a process, and no limit on calls in flight | Rows 38 and 39: 64 designs, and 128 calls at once | Answered |
| 61 | Every derived result is dropped on any write and rebuilt by a full scan | Row 15 | Answered |
| 62 | A prefix scan returns everything as one list, a count reads every value, and the link type is filtered after the scan | The `store` entry. Interface 1, rows 1 to 3 | Answered |
| 63 | Every open scans all records once and all links twice, and rebuilds the text index if the process did not close cleanly | Row 14. Interface 5, row 4 | Answered |
| 64 | A text-index commit on every write outside a batch, and before a search inside one | The `search` entry. Interface 5, row 3. Interface 4, row 5 | Answered |
| 65 | A search does about 27 link scans for each hit | Kept, decided on 2026-12-24 by the agent, under the owner's standing word of 2026-12-14 on gaps found in building. A hit's linked records are asked for by link type and by way, 14 types and so 28 reads for a hit, each narrowed by its key, so what is read is the links shown and not all a record has. The search is within its limit under the load of 100 callers: 95% in 0.57 s against 1 s. The `search` entry's words, "not from about 27 link scans per hit", were not met | Kept |
| 66 | The acting-agent lookup scans every contributor on every call | Row 26 | Answered |
| 67 | The usage file is opened and appended on every call | Row 32: not written, to start | Answered |
| 68 | The file export exports and hashes the whole design again after each burst of writes | Row 30 | Answered |
| 69 | One global lock on a read cache of 10,000 entries | Interface 1, row 7: no cache in `store` beyond the backend's own. Since 2026-12-23 `graph` holds records and links already read, at most 256 MiB for all open designs together (the shared `graph`'s `src/held.rs`) | Answered |
| 70 | One shared 128 MiB RocksDB cache | 128 MiB stands: the load of 100 callers met its mark on flo2.io's box with it, and 256 was no faster in the rehearsal (section 5) | Answered |
| 71 | A fixed 50 MB text-writer buffer for each open design | The buffer is held by an open writer, not by an open design, and a writer is open only while the index takes changes in (`crates/search/tests/one_writer.rs`). The whole container, with 64 designs allowed open, took at most 845 MiB of 1 GiB under the load of 100 callers on flo2.io's box; the writer's own share was not read apart | Answered |

### Section 9: the questions put to step 3

| # | Finding | What answers it | Status |
|---|---|---|---|
| 72 | 1. Are the four whole-design reports brought over as they are, or one check at a time? | One check at a time (the `checks` entry). Interface 6 says how | Answered |
| 73 | 2. Where do rules that belong to one kind of record live? | Rule 3, the `kinds` entry and interface 4 | Answered |
| 74 | 3. Which skills are kept? | Fourteen, on the owner's word; sixteen since 2026-12-18, with where-does-it-go and build-gate, whose texts he read and agreed that day; four more, on arguments and proofs, since 2026-12-25, which he agreed to that day | Answered |
| 75 | 4. Is creating the other 19 record types in scope? | Yes: a general constructor, the added constructors and a delete tool, on the owner's word | Answered |
| 76 | 5. Which tests become the acceptance checks? | Section 6 of this document, on the owner's word | Answered |
| 77 | 6. Which of the steps around a call are part of "each kept tool keeps its behaviour"? | Decided: the receipt, the reply-size limit, the cleaned-text note, one reply shape, hub routing, no guessing of the acting agent, hints kept, lessons on descriptions left out to start, and the notice of removal left until there is something to remove. Decided on 2026-12-03: the usage file is left out, to start (section 7) | Answered |
| 78 | 7. The store | The `store` entry and interface 1. RocksDB is what it is built on, decided on 2026-12-04, and the load of 100 callers met its mark on it. That it is the lasting choice is the owner's to say | In part |
| 79 | 8. Hosting, and serving 100 people at once | Rule 5 and the `host` entry. The load that "100 people at once" means was decided on 2026-12-02, and flo2-core met its mark on flo2.io's box on 2026-12-24 with 64 designs open, in one run (section 5) | Answered |
| 80 | 9. Which ways to start does flo2-core need? | Decided on 2026-12-05 and built (row 41) | Answered |

### What the step-back look did not establish

| # | Finding | What answers it | Status |
|---|---|---|---|
| 81 | Any timing | Timed on flo2.io's box: beside reflow2 on a copy of a real design on 2026-12-15, and under the load of 100 callers on 2026-12-23 and 24 (section 5) | Answered |
| 82 | Exact reach, which a call graph made by the compiler would settle | Ruled on 2026-12-02: set aside. Code is brought over piece by piece against its tests, and that settles reach in practice | Set aside |
| 83 | The reach of the steps around every call, as a line count | The lines of each module are after the tables; `callpath`, the steps around a call, has 2,222. There is no pass mark unless the owner sets one | Answered |
| 84 | What each test asserts | Each of the 1,063 server tests that call a kept tool is listed with what holds it here (section 6, 2026-12-22) | Answered |
| 85 | Whether any handler lets go of the lock part-way through a long analysis | It no longer bears on the structure: under rule 5 a read holds nothing a writer waits on | Answered |
| 86 | How often designs are reopened when hosted | Read on 2026-12-03 from flo2.io's logs, by counts only (section 12). The engine closes about 105 unused designs a day, and a typical run of calls on one design is 6 calls in under 3 minutes, so opening a design is an everyday event and rule 6 carries weight. flo2.io allows 64 designs open at once and closes an unused one after 15 minutes | Answered |
| 87 | The cost of argument handling inside the protocol library, and its connection time limits | The time limits were read from the library: a session unused is dropped after 5 minutes, one must open within 60 seconds, and a line is kept alive every 15 ([detailed design 13](detailed-design/13-host.md)). The cost of its arguments was not timed apart; a whole `get_node` call, with it, took 0.010 s at 95% under the load of 100 callers | Answered |

### The lines of each module

Rows 42 and 83 asked for them. Counted on 2026-12-24 at main 3cdb9bb8: lines of source that are not blank, not a comment
and not a test.

| Module | Lines | Module | Lines |
|---|---:|---|---:|
| `checks` | 19,985 | `hub` | 2,193 |
| `kinds` | 14,229 | `exchange` | 2,121 |
| `tools` | 12,725 | `views` | 2,059 |
| `host` | 7,654 | `store` | 1,964 |
| `graph` | 7,439 | `search` | 1,435 |
| `schema` | 3,201 | `reconcile` | 1,137 |
| `callpath` | 2,222 | `skills` | 264 |

About 78,600 in all.

### The nine findings no document answered, and what the owner ruled

Ruled by the owner on 2026-12-02, each on the agent's recommendation.

| Row | Finding | Ruling |
|---|---|---|
| 7 | Where reflow2's graph algorithms land | The finding of communities goes in `checks`, with the report that uses it. The centrality measure becomes a derived result in `views` |
| 11 | How a property's value is stored, and which kinds of value are indexed | reflow2's way is kept, and interfaces 2 and 3 say so. Changed only if a measurement asks |
| 24 | How many times a call's arguments are copied and walked | A rule in interface 7: each stage reads the arguments once. Checked with a counter |
| 46 | What the 22 tools added to the starting 44 reach, and which of reflow2's files come over | The reach is measured again for all 66 tools before building starts, and the files are listed. Run on 2026-12-02 (section 11) |
| 71 | The text index's writing buffer, 50 MB for each open design in reflow2 (400 MB with 8 designs open) | One of the memory points read during the 100-at-once load (section 5) |
| 82 | Exact reach, from a call graph made by the compiler | Set aside. Code is brought over piece by piece against its tests, and that settles reach in practice |
| 83 | The size of the steps around every call | The lines of each module are reported as it is built. No pass mark unless the owner sets one |
| 86 | How often a design is reopened when hosted | Read from flo2.io's logs, by counts only, when the owner gives the word. The owner gave it on 2026-12-03, and the logs were read the same day (section 12) |
| 87 | What the protocol library costs for each call's arguments, and its connection time limits | Measured when `host` is built |

## 9. Not done in this first pass

- The table for requirement 12 was read by someone other than its author on 2026-12-24 (section 8).
- The checks have their files since the modules they check were built; section 2 names them.
- The acceptance suite's cases are listed one by one since 2026-12-22 (section 6).

## 10. The measurement of the real flo2.io designs, run on 2026-12-02

The owner asked for it on 2026-12-02, and it was run that day as decided: counts only, and no content of any
design, no design's name and no person's name. It is the one check in this document that needs no flo2-core code.

**How it was taken.** It read flo2.io's own backup of 04:14 UTC that morning, which is made with the design engine
stopped, so every design in it is a whole copy and the live server was not touched. The backup holds 80 designs;
one made later that day is not in it. Each design was exported by reflow2 0.105.0, the version flo2.io runs. Each
export was then imported into an empty design by reflow2 0.105.0 twice: once as a check that writes nothing, and
once for real, into a throwaway design that was exported again.

| What was counted | Result |
|---|---|
| Designs exported, each file stamped 0.105.0 and carrying a content hash | 80 of 80 |
| Records and links in all | 31,857 and 139,422 |
| Records in one design | from 4 to 9,472; the median is 108, and 22 designs hold fewer than 50 |
| Record types and link types in use | 25 of 28, and 60 of 71 |
| Faults against the 0.105.0 schema | 0, in every design |
| Links skipped because an end is missing | 0 |
| Old forms converted, and defaults filled in | 0 |
| Imported for real and exported again | 80 of 80: the same counts, the same design id and the same content hash |
| Records that arrived settled with no signature made at the import | 927, in 8 designs; reported and not refused (interface 11, section 4, point 3) |
| Imports whose report notes hidden characters in a text | 1 design. flo2-core takes them out since 2026-12-23, so this design comes back with another content hash |
| Export files over 4 MiB, the size a hosted request may be | 4 of 80; the largest is 51 MB, and the median is 183 KB |
| Longest export, check and import, on a laptop | 4.8, 7.5 and 9.0 seconds, all on the largest design |

**What it shows.**

- **No real design holds anything the import tool would refuse.** By the decision of 2026-12-02, "keep everything"
  is therefore not built (interface 11, section 8).
- **reflow2 0.105.0 reads back every one of its own files without loss.** That is the mark flo2-core has to meet in
  the first check of requirement 3. It is not that check: flo2-core has no code, so nothing of flo2-core was run.
- **Four designs cannot be sent in one hosted call at the present size limit.** The owner decided on
  2026-12-02 that such a design is imported from the shell, by a path, and the hosted limit stays as it is
  (interface 12, section 6). Decided on 2026-12-03: the smaller designs are moved the same way, so every design
  is moved from the shell by a path. Who runs it on the host is left until there is a program to import into.

**What it does not show.**

- No import converted an old form or filled in a default, so real designs did not exercise those paths. Their
  checks need files made for the purpose.
- It is one morning's copy. Designs change, and one was not in it. The owner decided on 2026-12-02 that the
  measurement is taken again just before designs are moved across, in the same way.

## 11. The reach of the 66 kept tools in reflow2, run on 2026-12-02

The owner ruled on 2026-12-02 that the reach is measured again for all 66 kept tools before building starts, and
asked for it the same day. It reads reflow2's source and needs no flo2-core code. The whole result, with every one
of reflow2's 215 source files in a class, is [what the 66 tools reach](what-the-66-tools-reach.md). This section is
its summary.

**How it was taken.** The script of step 2 was run again, unchanged, on reflow2 at its tag `v0.105.0`. Its output
is byte for byte what step 2 kept, so the figures for the 44 starting tools are unchanged. A second script follows
the same map of calls from the handlers of all 66 kept tools. Each figure is a pair, low to high, because names are
matched by reading text and not by the compiler.

| What was counted | Library | Server (handlers down) |
|---|---:|---:|
| Lines inside functions | 55,170 | 34,381 |
| Reached by the 44 starting tools | 33,955 to 36,152 (62% to 66%) | 14,782 to 16,574 (43% to 48%) |
| Reached by the 66 kept tools | 36,995 to 38,631 (67% to 70%) | 16,577 to 18,015 (48% to 52%) |
| What the 22 added tools bring beyond the 44 (low) | 3,040 | 1,795 |
| Reached only by the tools left out (low) | 13,974 (25%) | 5,340 (16%) |
| Reached by no tool's handler (low) | 4,201 (8%) | 12,464 (36%) |

| Class of file | Library files | Server files |
|---|---:|---:|
| Comes over whole (the kept tools reach 95% or more of it) | 39 | 11 |
| Comes over in part (30% to 95%) | 52 | 35 |
| Comes over in small part (under 30%) | 10 | 21 |
| In doubt (reached only on the high figure) | 9 | 7 |
| Stays behind (only tools left out reach it) | 9 | 2 |
| Outside the tools (no handler reaches it; not judged) | 5 | 7 |
| No function lines (types, constants or a list of modules; not judged) | 6 | 2 |
| | **130** | **85** |

**What it shows.**

- **The 22 added tools add a tenth to what the 44 reached**: 4,835 lines on 48,737, library and server together.
  The figures given when each group was decided hold: 3,897 lines for the seventeen, 61 for the tool that deletes
  a record, and 877 for the four hub tools.
- **The two files step 2 named come over whole.** `genesis.rs` was not reached and is now reached in full;
  `closure.rs` was 7% reached and is now 97%.
- **The 66 tools are a third of reflow2's tools and reach two thirds of its library.** A quarter of the library is
  reached only by tools that are left out.
- **What stays behind is mostly parts of files, not whole files.** Of the 13,974 library lines that only left-out
  tools reach, 5,670 are in files no kept tool reaches and 8,304 are inside files that come over. Only 18 library
  files stay behind or are in doubt, and 101 come over at least in part.

**What it does not show.**

- **Anything about the code outside a tool's handler**: starting the program, serving over HTTP and the steps
  around every call, 36% of the server's lines. The interface documents for `host` and `callpath` say what
  flo2-core does there, and row 83 has its size reported as those modules are built.
- **Exact reach.** The low and the high figure differ by about 3,000 lines. Row 82 set the compiler's call graph
  aside.
- **Types and constants**, which the script does not follow.
- **Which module each file's code goes to.** The module list is written by tool. A first pass at a table from
  reflow2's files to the thirteen modules, as a proposal, is in
  [where reflow2's code goes](where-reflow2s-code-goes.md). It also found twelve false links in the map of calls:
  with them cut, the server's low figure is 15,818 lines, not 16,577.

## 12. The reading of flo2.io's logs, run on 2026-12-03

Row 86 of section 8 asked how often a design is reopened when hosted, and the load of section 5 needed to know
which tools are called and how often. The owner gave the word on 2026-12-03 to read flo2.io's logs for both, by
counts only: no name of a person or a design was read or kept, and nothing a call carried. Nothing on flo2.io was
changed. Two logs were read, and they do not cover the same days.

**The call log**, 71 days from 2026-09-24 to 2026-12-03: 43,739 calls by 7 callers, naming 86 designs.

| What | Count |
|---|---|
| Calls that named one of reflow2's tools | 37,237 |
| Of those, calls to the 66 kept tools | 33,152, which is 89% |
| Kept tools called at least once | all 66 |
| Calls to the 66 that read, and that write | 43% and 57% |
| Minutes with at least one call | 9,577 |
| Calls in such a minute | 3 in the middle one; 27 or fewer in 99 of 100 |
| The busiest minute, and the busiest second | 186 calls, and 19 calls |
| Callers in one hour | 1 in the middle hour; never more than 3 |
| Share of the calls on the busiest design, the busiest 5 and the busiest 25 | 23.5%, 60.9% and 89.6% |
| Runs of calls on one design, a run ending when 15 minutes pass with none | 3,147; the middle run is 6 calls in 2.6 minutes, and 577 runs are one call |

The share of each of the 66 tools is in section 5.

**The engine's own log.** reflow2 writes a line each time it closes a design, with the reason. That log exists
only since the engine's container was made on 2026-11-28, so it covers 5.8 days.

| What | Count |
|---|---|
| Designs closed | 681, over 83 different designs |
| Closed because unused for 15 minutes | 609, about 105 a day |
| Closed to make room for another | 37 |
| Closed because the server was stopping | 35 |
| Calls refused because every open design was busy | none found, in either log |
| Designs flo2.io allows open at once | 64. reflow2's own figure, unless set, is 8 |

**The two logs disagree, and the engine's is the one to believe.** In the same 5.8 days the call log shows 199
openings, over 15 designs. The engine closed 681, over 83. So counting from the call log alone gives about a
third of the openings and a fifth of the designs. 334 of the 609 closes of an unused design came in twelve
sweeps, each closing 22 to 31 designs in the same second; the rest came in ones, twos and threes. The closes are
spread over the day and are not gathered at the hour of the nightly backup.

**What it shows.**

- **Opening a design is an everyday event.** About 105 unused designs are closed each day and opened again
  later, and a typical run of calls on one design is short. So what an open costs is paid many times a day, which
  is what rule 6 of the module list is for.
- **Far more than 8 designs are open together in real use.** The sweeps of 22 to 31 say so, and flo2.io already
  sets 64.
- **Real use is far below the load of section 5.** That load holds 20 calls a second for ten minutes. In 71 days
  no second had 20 calls, the busiest minute had 186, and no hour had more than 3 callers.
- **Real use writes more than it reads**, among the 66 tools: 57% to 43%.

**What it does not show.**

- **What opens the designs that no call names.** It was not established. A call made across a hub's members
  would fit: a hub's address serves a view over its members, and a sweep is the size of a hub's member list. It
  was not tested, and it is not recorded as the cause. On 2026-12-03 the owner left it open until `hub` is
  designed in detail.
- **How long an open takes.** No timing was read; the owner's word was for counts.
- **More than six days of opening and closing.** The engine's log is that short. The count is taken again when
  the load is run.
