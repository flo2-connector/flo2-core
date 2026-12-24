//! A hit of `search_design` says how many days old a dated finding is, so a recorded reply holds the age of the day it was
//! recorded, and every comparison with it failed from the next midnight on (met on 2026-12-24). The comparisons hold
//! flo2-core's age to the hit's own date and to today (`shared/as_here.rs`). Here it is shown that this is as narrow as it
//! says: an age that is right on another day than the recorded one passes, and one that is wrong is still a difference.

use serde_json::{Value, json};

#[path = "shared/as_here.rs"]
#[allow(dead_code)]
mod as_here;
use as_here::{an_age_is_counted_to_today, difference};

/// 2026-12-24, counted from 1970-01-01: 296 days after 2026-03-02 is 2026-12-23.
const TODAY: i64 = 20_811;

fn hit(as_of: &str, age: Value) -> Value {
    json!({"hits": [{"node_id": "fact:fog", "as_of": as_of, "age_days": age}]})
}

fn differs(ours: Value, today: i64) -> bool {
    let (mut ours, mut theirs) = (ours, hit("2026-03-02", json!(296)));
    an_age_is_counted_to_today(&mut ours, &mut theirs, today);
    difference(&ours, &theirs, "").is_some()
}

#[test]
fn an_age_that_is_right_today_passes_whatever_day_the_reply_was_recorded() {
    for later in [0, 1, 67, 400] {
        let ours = hit("2026-03-02", json!(297 + later));
        assert!(!differs(ours, TODAY + later), "{later} days on");
    }
    // Answered just before midnight, and read just after it.
    assert!(!differs(hit("2026-03-02", json!(296)), TODAY));
}

#[test]
fn an_age_that_is_wrong_or_missing_and_another_date_are_differences() {
    for wrong in [
        json!(295),
        json!(298),
        json!(-297),
        json!("297"),
        Value::Null,
    ] {
        assert!(differs(hit("2026-03-02", wrong.clone()), TODAY), "{wrong}");
    }
    assert!(differs(hit("2026-03-01", json!(298)), TODAY));
    assert!(differs(
        json!({"hits": [{"node_id": "fact:fog", "as_of": "2026-03-02"}]}),
        TODAY
    ));
}
