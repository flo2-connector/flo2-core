//! The finder of a hosted call: which designs it opens, on whose word, and how long it waits.

use std::sync::Arc;
use std::time::{Duration, Instant};

use callpath::session::Stop;
use hub::finder::{Finder as _, Members, NotFound};
use serde_json::{Value, json};

use super::Folder;
use super::stand_in::StandIn;
use crate::below::Design as _;
use crate::designs::{Designs, Settings};
use crate::session::{CallerRule, Finder};

fn designs(below: &StandIn, folder: &Folder) -> Designs<StandIn> {
    let settings = Settings {
        read_only: false,
        max_open: 2,
        idle: None,
    };
    Designs::new(below.clone(), folder.0.clone(), settings)
}

fn finder(
    d: &Designs<StandIn>,
    here: &str,
    rule: &CallerRule,
    meta: Value,
    stop: Stop,
) -> Arc<Finder<StandIn>> {
    Arc::new(Finder::for_call(d, here, rule, meta.as_object(), stop))
}

/// One find, on a thread that may wait, as a call makes it: the id found, let go at once.
async fn found(
    finder: &Arc<Finder<StandIn>>,
    id: &str,
    by: Option<Instant>,
) -> Result<String, NotFound> {
    let (finder, id) = (Arc::clone(finder), id.to_string());
    tokio::task::spawn_blocking(move || finder.find(&id, by).map(|held| held.design().id()))
        .await
        .unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn only_what_the_gateway_listed_is_opened_and_nothing_with_no_gateway() {
    let (below, folder) = (StandIn::default(), Folder::new("listed"));
    let [here, listed, other] = ["here", "listed", "other"].map(|name| folder.design(&below, name));
    let d = designs(&below, &folder);
    let gateway = CallerRule::hosted(Some("a gateway"));
    let meta = json!({
        "reflow2/readable_graph_ids": [here, listed],
        "reflow2/view_graph_ids": [here, listed, other],
    });
    let opens = below.asked("open");
    let by_the_gateway = finder(&d, &here, &gateway, meta.clone(), Stop::default());
    assert_eq!(
        by_the_gateway.members(),
        Some(Members {
            hub: here.clone(),
            named: vec![listed.clone(), other.clone()],
            readable: vec![listed.clone()],
            not_readable: vec![other.clone()],
        })
    );
    assert_eq!(by_the_gateway.may_read(&other), Some(false));
    let not_listed = found(&by_the_gateway, &other, None).await.unwrap_err();
    assert!(matches!(&not_listed, NotFound::NotHere(why) if why.starts_with("REFUSED")));
    let by_nobody = finder(&d, &here, &CallerRule::Undeclared, meta, Stop::default());
    assert_eq!(
        (by_nobody.members(), by_nobody.may_read(&listed)),
        (None, None)
    );
    let nobody = found(&by_nobody, &listed, None).await.unwrap_err();
    assert!(nobody.words().contains("establishes who is calling"));
    assert_eq!(below.asked("open"), opens, "nothing was opened for these");
    assert_eq!(found(&by_the_gateway, &listed, None).await.unwrap(), listed);
    assert_eq!(below.asked("open"), opens + 1);
}

/// What the finder says of a design that fails below, and that one found is held until it is let go.
#[tokio::test(flavor = "multi_thread")]
async fn a_design_found_is_held_and_one_that_fails_below_is_not_now() {
    let (below, folder) = (StandIn::default(), Folder::new("found"));
    let [here, one, two] = ["here", "one", "two"].map(|name| folder.design(&below, name));
    let d = designs(&below, &folder);
    let gateway = CallerRule::hosted(Some("a gateway"));
    let meta = json!({"reflow2/readable_graph_ids": [one, two]});
    let finder = finder(&d, &here, &gateway, meta, Stop::default());
    below.fail("open", "the disk said no");
    let failed = found(&finder, &two, None).await.unwrap_err();
    assert!(matches!(&failed, NotFound::NotNow(why) if why.contains("the disk said no")));
    below.mend("open");
    let hub = d.hold(&here).await.unwrap();
    // With the hub's own design held too, both places are taken: no third is opened until this one is let go.
    let place = folder.store("one");
    tokio::task::spawn_blocking(move || {
        let held = finder.find(&one, None).unwrap();
        assert!(below.is_open(&place));
        assert_eq!(held.design().id(), one);
        held.follow_the_record().unwrap();
        let busy = finder.find(&two, None).unwrap_err();
        assert!(matches!(busy, NotFound::NotNow(_)), "{busy:?}");
        drop(held);
        assert!(finder.find(&one, None).is_ok());
    })
    .await
    .unwrap();
    drop(hub);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_find_waits_no_longer_than_the_calls_clock_or_its_stop() {
    let (below, folder) = (StandIn::default(), Folder::new("waits"));
    let [here, one] = ["here", "one"].map(|name| folder.design(&below, name));
    let d = designs(&below, &folder);
    let gateway = CallerRule::hosted(Some("a gateway"));
    let meta = json!({"reflow2/readable_graph_ids": [one]});
    let long = Duration::from_millis(1500);
    below.opening_takes(long);
    let begun = Instant::now();
    let stop = Stop::default();
    let finder = finder(&d, &here, &gateway, meta, stop.clone());
    let soon = Some(Instant::now() + Duration::from_millis(50));
    let late = found(&finder, &one, soon).await.unwrap_err();
    assert!(matches!(late, NotFound::NotInTime(_)), "{late:?}");
    stop.raise();
    let stopped = found(&finder, &one, None).await.unwrap_err();
    assert!(matches!(&stopped, NotFound::NotNow(why) if why.contains("stopped")));
    assert!(begun.elapsed() < long, "neither waited for the open");
}
