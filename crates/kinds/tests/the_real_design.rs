//! `kinds` on the real modules below it, held to the stand-ins: every group of checks of `common/mod.rs` runs on an open
//! design in memory with its kept results and its text index, and on the stand-ins, and the two then hold the same
//! records, with the same times, and the same links. The units' own tests run on the stand-ins alone, so what differs here
//! would be wrong there.

mod common;

use std::time::Duration;

use common::{DESIGN_ID, StandIns, World};
use graph::{CommitView, Design, Reader, Writer, WriterFacts};
use kinds::common::definitions::{search_definitions, view_definitions};
use search::{IndexPlace, ReadsAlike, Search};
use views::{Results, Views};

struct Real {
    design: Design,
    views: Views,
    search: Search,
}

impl Real {
    fn new() -> Self {
        let design =
            Design::in_memory(graph::settings(schema::the_schema()), DESIGN_ID, "test").unwrap();
        design.set_clock(common::clock());
        kinds::register_rules(&design, None).unwrap();
        let views = Views::register(&design, view_definitions()).unwrap();
        let definitions = search_definitions();
        let search =
            Search::attach(&design, definitions, &IndexPlace::Memory, views.clone()).unwrap();
        Real {
            design,
            views,
            search,
        }
    }
}

impl World for Real {
    fn write(&self, facts: WriterFacts, work: &mut dyn FnMut(&mut dyn Writer, &dyn ReadsAlike)) {
        let mut batch = self.design.batch(Duration::from_secs(5), facts).unwrap();
        work(&mut batch, &self.search);
        batch.commit().unwrap();
    }

    fn read(&self, work: &mut dyn FnMut(&dyn CommitView, &dyn Results)) {
        work(&self.design.view(), &self.views);
    }
}

/// Everything a view holds, in words: each record with its times and its reading in full, and each link.
fn held(view: &dyn Reader) -> Vec<String> {
    let schema = schema::the_schema();
    let mut out = Vec::new();
    for record_type in schema.record_types() {
        for record in view.records_of_type(record_type).unwrap() {
            let record = record.unwrap();
            let stamps = view.stamps(record_type, &record.id).unwrap();
            let reading = view.reading(record_type, &record.id).unwrap().unwrap();
            out.push(format!("{record:?} {stamps:?} {:?}", reading.fields));
        }
    }
    for link_type in schema.link_types() {
        for link in view.links_of_type(link_type).unwrap() {
            out.push(format!("{:?}", link.unwrap()));
        }
    }
    out
}

macro_rules! on_both {
    ($($check:ident),* $(,)?) => {$(
        #[test]
        fn $check() {
            let (real, stand_ins) = (Real::new(), StandIns::new());
            common::$check(&real);
            common::$check(&stand_ins);
            let (theirs, ours) = (held(&real.design.view()), held(&*stand_ins.design.view()));
            assert!(!theirs.is_empty());
            assert_eq!(ours, theirs);
        }
    )*};
}

on_both!(
    each_link_tool_draws_the_link_it_names,
    a_link_by_its_tools_name_an_authors_a_rulings_and_a_review,
    what_is_sent_to_another_design_and_received_from_it_is_listed,
    the_owners_word_is_a_contributors_and_signed_as_one,
    who_acted_is_said_where_a_link_or_an_answer_leaves_it_out,
    a_pin_of_another_design_is_declared_revised_and_read_back,
    a_text_that_reads_like_one_held_is_found_and_a_judgement_on_it_kept,
    what_a_write_or_an_import_replaces_is_kept_and_a_change_is_recorded,
    a_components_build_and_a_withdrawn_record_are_read_from_the_kept_results,
    a_plan_is_read_as_it_stands_and_a_delete_that_would_lose_it_is_refused,
    a_question_for_a_finding_is_put_once_and_the_notes_of_a_reply_are_read,
    a_failed_route_names_what_it_was_a_route_to,
);
