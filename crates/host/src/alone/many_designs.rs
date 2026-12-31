//! Many designs in one process: when each is opened, held and closed, and what a failed ask below comes to.

use std::collections::HashMap;
use std::time::Duration;

use tokio::time::Instant;

use super::stand_in::{Held, StandIn, held_at, put_at};
use super::{Folder, named};
use crate::below::Design as _;
use crate::designs::{Designs, ForACopy, Refusal, Settings, follow_the_record};

/// The designs of `folder`, none of which is closed for being unused.
fn designs(below: &StandIn, folder: &Folder, max_open: usize) -> Designs<StandIn> {
    closing_after(below, folder, max_open, None)
}

fn closing_after(
    below: &StandIn,
    folder: &Folder,
    max_open: usize,
    idle: Option<Duration>,
) -> Designs<StandIn> {
    let settings = Settings {
        read_only: false,
        max_open,
        idle,
    };
    Designs::without_the_sweep(below.clone(), folder.0.clone(), settings)
}

#[tokio::test(flavor = "multi_thread")]
async fn many_requests_open_a_design_once_and_the_last_to_let_go_lets_it_close() {
    let (below, folder) = (StandIn::default(), Folder::new("once"));
    let id = folder.design(&below, "one");
    let before = below.asked("open");
    below.opening_takes(Duration::from_millis(100));
    let d = closing_after(&below, &folder, 8, Some(Duration::ZERO));
    let asks: Vec<_> = (0..8)
        .map(|_| {
            let (d, id) = (d.clone(), id.clone());
            tokio::spawn(async move { d.hold(&id).await.unwrap() })
        })
        .collect();
    let mut holds = Vec::new();
    for ask in asks {
        holds.push(ask.await.unwrap());
    }
    assert_eq!(below.asked("open"), before + 1);
    assert_eq!(d.opens(), 1);
    assert_eq!(
        d.below().asked("open"),
        before + 1,
        "it hands on the same ones"
    );
    let last = holds.pop().unwrap();
    assert_eq!((last.id(), last.design().id()), (id.as_str(), id.clone()));
    assert_eq!(last.store(), folder.store("one"));
    drop(holds);
    assert_eq!(d.views().await, (2, Some(Duration::from_secs(3))));
    assert_eq!(d.places().await, (1, 8));
    assert!(d.sweep().await.is_empty(), "one request still holds it");
    drop(last);
    assert_eq!(d.sweep().await, [id]);
    assert!(!below.is_open(&folder.store("one")));
    assert_eq!(d.open_count().await, 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn no_more_stores_are_open_than_the_limit_and_the_one_used_longest_ago_makes_room() {
    let (below, folder) = (StandIn::default(), Folder::new("limit"));
    let [a, b, c] = ["a", "b", "c"].map(|name| folder.design(&below, name));
    let d = designs(&below, &folder, 2);
    drop(d.hold(&a).await.unwrap());
    tokio::time::sleep(Duration::from_millis(5)).await;
    drop(d.hold(&b).await.unwrap());
    tokio::time::sleep(Duration::from_millis(5)).await;
    drop(d.hold(&c).await.unwrap());
    let open = ["a", "b", "c"].map(|name| below.is_open(&folder.store(name)));
    assert_eq!(open, [false, true, true], "a was used longest ago");
    let (held_a, held_c) = (d.hold(&a).await.unwrap(), d.hold(&c).await.unwrap());
    let busy = d.hold(&b).await.unwrap_err();
    assert_eq!((busy.status(), busy.retry_after()), (503, Some(5)));
    assert!(busy.text(&b).contains("its limit of 2 open design(s)"));
    drop((held_a, held_c));
    assert_eq!(d.hold(&b).await.unwrap().design().id(), b);
    assert_eq!(below.most_open(), 2);
}

/// Each way an open can fail below: what the caller is told, that it is not asked again within 30 seconds, and that no
/// store is left open.
#[tokio::test(flavor = "multi_thread")]
async fn an_open_that_fails_below_is_said_remembered_and_leaves_no_store_open() {
    let (below, folder) = (StandIn::default(), Folder::new("fails"));
    let id = folder.design(&below, "one");
    for ask in ["look_first", "open", "put_together"] {
        below.fail(ask, "the disk said no");
        let d = designs(&below, &folder, 8);
        let why = d.hold(&id).await.unwrap_err();
        assert!(
            matches!(&why, Refusal::CouldNotOpen(words) if words.contains("the disk said no")),
            "{ask}: {why:?}"
        );
        assert_eq!((why.status(), why.retry_after()), (503, Some(30)), "{ask}");
        let asked = below.asked(ask);
        below.mend(ask);
        assert_eq!(d.hold(&id).await.unwrap_err(), why, "{ask}");
        assert_eq!(below.asked(ask), asked, "{ask} was not asked again");
        assert!(!below.is_open(&folder.store("one")), "{ask}");
    }
}

/// A design written under a version not known is refused before its store is opened, and opened for reading only, which
/// changes no file, it is not looked at first.
#[tokio::test(flavor = "multi_thread")]
async fn a_design_that_may_not_be_written_is_not_opened_for_writing() {
    let (below, folder) = (StandIn::default(), Folder::new("version"));
    let id = folder.design(&below, "one");
    let store = folder.store("one");
    let later = Held {
        version: 2,
        ..held_at(&store).unwrap()
    };
    put_at(&store, &later);
    let (opens, looks) = (below.asked("open"), below.asked("look_first"));
    let refused = designs(&below, &folder, 8).hold(&id).await.unwrap_err();
    assert!(refused.text(&id).contains("written under version 2"));
    assert_eq!(below.asked("open"), opens);
    let settings = Settings {
        read_only: true,
        max_open: 8,
        idle: None,
    };
    let reading = Designs::new(below.clone(), folder.0.clone(), settings);
    assert_eq!(reading.hold(&id).await.unwrap().design().id(), id);
    assert_eq!(below.asked("look_first"), looks + 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn what_is_no_design_is_not_found_and_a_store_that_names_another_id_is_let_go() {
    let (below, folder) = (StandIn::default(), Folder::new("another"));
    let id = folder.design(&below, "one");
    let gone = folder.design(&below, "gone");
    let d = designs(&below, &folder, 8);
    d.address(&id).await.unwrap();
    let nowhere = d.address("0000000000000000").await.unwrap_err();
    assert_eq!((nowhere.status(), nowhere.retry_after()), (404, None));
    // Its folder is there when it is looked for, and its store is not when it is opened.
    std::fs::remove_file(folder.store("gone").join("held.json")).unwrap();
    assert_eq!(d.hold(&gone).await.unwrap_err().status(), 404);
    // The store's own record names another id than the file beside it.
    let store = folder.store("one");
    put_at(
        &store,
        &Held {
            graph_id: "ffffffffffffffff".to_string(),
            version: 1,
            ..Held::default()
        },
    );
    let refused = d.hold(&id).await.unwrap_err();
    assert_eq!(refused.status(), 404);
    assert!(refused.text(&id).contains("ffffffffffffffff"));
    assert!(!below.is_open(&store));
    assert_eq!(named(&store), id, "the file is never rewritten");
}

/// A close that fails below is said and is not counted as closed, and the design can be asked for again.
#[tokio::test(flavor = "multi_thread")]
async fn a_close_that_fails_is_not_counted_as_closed_and_holds_nothing_up() {
    let (below, folder) = (StandIn::default(), Folder::new("close-fails"));
    let id = folder.design(&below, "one");
    let d = closing_after(&below, &folder, 8, Some(Duration::ZERO));
    for ask in ["take_apart", "close"] {
        drop(d.hold(&id).await.unwrap());
        below.fail(ask, "the disk said no");
        assert!(d.sweep().await.is_empty(), "{ask}");
        below.mend(ask);
        assert_eq!(d.open_count().await, 0, "{ask}");
    }
    assert_eq!(d.hold(&id).await.unwrap().design().id(), id);
}

/// A close that takes longer than the stop allows, and one that fails, are each named as what they are. Until 2026-12-31
/// both were named as held, which sent the reader to look for a request that was not there.
#[tokio::test(flavor = "multi_thread")]
async fn the_stop_tells_a_slow_close_and_a_failed_one_from_a_design_still_held() {
    let (below, folder) = (StandIn::default(), Folder::new("stop-slow"));
    let id = folder.design(&below, "one");
    let stop = async || {
        let d = designs(&below, &folder, 8);
        drop(d.hold(&id).await.unwrap());
        let by = Instant::now() + Duration::from_millis(100);
        let all = d.close_all(by, &HashMap::new()).await;
        (all.designs, all.still_held, all.not_finished, all.failed)
    };
    let (none, one) = (Vec::new(), vec![id.clone()]);
    below.fail("close", "the disk said no");
    assert_eq!(stop().await, (1, none.clone(), none.clone(), one.clone()));
    below.mend("close");
    below.closing_takes(Duration::from_millis(400));
    assert_eq!(stop().await, (1, none.clone(), one, none));
}

#[tokio::test(flavor = "multi_thread")]
async fn the_stop_closes_what_is_let_go_names_what_is_held_and_opens_nothing_more() {
    let (below, folder) = (StandIn::default(), Folder::new("stop"));
    let [a, b] = ["a", "b"].map(|name| folder.design(&below, name));
    let d = designs(&below, &folder, 8);
    drop(d.hold(&a).await.unwrap());
    let held = d.hold(&b).await.unwrap();
    assert!(!d.stopping());
    let by = Instant::now() + Duration::from_millis(100);
    let all = d.close_all(by, &HashMap::new()).await;
    assert_eq!((all.designs, all.still_held), (2, vec![b.clone()]));
    assert!(d.stopping());
    assert!(!below.is_open(&folder.store("a")));
    assert_eq!(held.design().id(), b, "the one held still answers");
    let (opens, refused) = (below.asked("open"), d.hold(&a).await.unwrap_err());
    assert_eq!((refused.status(), refused.retry_after()), (503, Some(5)));
    assert_eq!(below.asked("open"), opens);
}

/// A copy takes an open design as it is and claims a closed one, which no request opens until the copy is over.
#[tokio::test(flavor = "multi_thread")]
async fn a_copy_holds_an_open_design_and_claims_a_closed_one() {
    let (below, folder) = (StandIn::default(), Folder::new("claim"));
    let [a, b] = ["a", "b"].map(|name| folder.design(&below, name));
    let d = designs(&below, &folder, 8);
    drop(d.hold(&a).await.unwrap());
    let wait = Duration::from_secs(20);
    let of_a = d.for_a_copy(&a, &folder.store("a"), wait).await.unwrap();
    assert!(matches!(&of_a, ForACopy::Open(hold) if hold.id() == a));
    let of_b = d.for_a_copy(&b, &folder.store("b"), wait).await.unwrap();
    assert!(matches!(&of_b, ForACopy::Closed(claim) if claim.store() == folder.store("b")));
    let asks = {
        let (d, b) = (d.clone(), b.clone());
        tokio::spawn(async move { d.hold(&b).await.unwrap().design().id() })
    };
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert!(!below.is_open(&folder.store("b")), "the copy has it");
    drop(of_b);
    assert_eq!(asks.await.unwrap(), b);
}

/// An import into an empty design gives it the file's id: the identity file follows, and the design is then found by it.
#[tokio::test(flavor = "multi_thread")]
async fn the_identity_file_follows_the_id_a_call_gave_the_design() {
    let (below, folder) = (StandIn::default(), Folder::new("follows"));
    let id = folder.design(&below, "one");
    let d = designs(&below, &folder, 8);
    let hold = d.hold(&id).await.unwrap();
    follow_the_record(&hold, &id).unwrap();
    assert_eq!(named(hold.store()), id, "nothing changed");
    follow_the_record(&hold, "eeeeeeeeeeeeeeee").unwrap();
    assert_eq!(named(hold.store()), id);
    std::fs::remove_dir_all(folder.at("one")).unwrap();
    let why = follow_the_record(&hold, "eeeeeeeeeeeeeeee").unwrap_err();
    assert!(why.contains(&format!("took the id {id}")), "{why}");
}
