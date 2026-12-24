// From reflow2 0.105.0 crates/reflow2-core/src/foundation/store/engine/stamps.rs: the clock, the time format and the
// reserved names kept; the seal and its key not carried (decided 2026-12-02); the stamps moved out of the property map
// to the front of the record's value (choice G2).
//! The times written on a record, and which kind of batch wrote them (choice G2).
//!
//! A record's stored value starts with its stamps: when it was created, when it last changed, and whether those
//! were written by an ordinary batch or came with an import. The properties follow, as one MessagePack map with
//! its names sorted (`schema`'s choice S4), so the property map holds exactly what the caller wrote.
//!
//! Two more times follow the first two (2026-12-17; increment "a change leaves something owed", step 1): when the
//! record's words last changed, and when it last answered. reflow2 0.105.0 has neither. The words are the type's
//! full-text properties, which `schema` names; a record is marked as having answered when a kind asks
//! ([`crate::Batch::mark_answered`]). Neither time ever goes back within a design: a write takes the later of the
//! clock and one microsecond past the newest of them the design holds ([`later_than`]), which `meta` keeps. The
//! two older times are written exactly as before.

use std::sync::Arc;

use crate::{GraphError, Properties};

/// The reserved name of a record's creation time. A caller's write naming it is refused (interface 3, rule 9).
pub const STAMP_CREATED: &str = "server_created_at";
/// The reserved name of the time a record last changed.
pub const STAMP_CHANGED: &str = "server_changed_at";
/// reflow2's reserved name for the seal over both times. No seal is kept (decided 2026-12-02); the name stays
/// reserved, so a write naming it is refused as in reflow2.
pub(crate) const STAMP_SEAL: &str = "server_seal";
/// The reserved name of the time a record's words last changed: the last write that made the record or changed
/// the value of one of its type's full-text properties. flo2-core's own: reflow2 0.105.0 does not know it.
pub const STAMP_WORDS: &str = "server_words_changed_at";
/// The reserved name of the time a record last answered: the last time a kind marked it
/// ([`crate::Batch::mark_answered`]). flo2-core's own: reflow2 0.105.0 does not know it.
pub const STAMP_ANSWERED: &str = "server_answered_at";
/// The two reserved names reflow2 0.105.0 does not know.
pub(crate) const STAMP_NAMES_ADDED: [&str; 2] = [STAMP_WORDS, STAMP_ANSWERED];
/// Every reserved stamp name.
pub const STAMP_NAMES: [&str; 5] = [
    STAMP_CREATED,
    STAMP_CHANGED,
    STAMP_SEAL,
    STAMP_WORDS,
    STAMP_ANSWERED,
];

/// When a record was created and last changed, and whether by an ordinary batch or an import; and when its words
/// last changed and when it last answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stamps {
    /// When the record was created, if that was recorded.
    pub created: Option<String>,
    /// When its properties last changed, if that was recorded.
    pub changed: Option<String>,
    /// When its words last changed, if that was recorded: the last write that made the record or changed the
    /// value of one of its type's full-text properties. A record stored before 2026-12-17, or brought in from a
    /// file that states none, has none.
    pub words: Option<String>,
    /// When it last answered, if it ever did: the last time a kind marked it ([`crate::Batch::mark_answered`]).
    pub answered: Option<String>,
    /// Whether these times were written here or came in with an import.
    pub origin: StampOrigin,
}

/// Whether a record's times were written by an ordinary batch or came with an import.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StampOrigin {
    /// Written here, by an ordinary batch, from this program's clock.
    Written,
    /// Brought in by an import, as the import file stated them.
    Imported,
}

/// The times an import brings for one record.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImportedTimes {
    /// When the record was created, as the file states it.
    pub created: Option<String>,
    /// When it last changed, as the file states it.
    pub changed: Option<String>,
    /// When its words last changed, as the file states it.
    pub words: Option<String>,
    /// When it last answered, as the file states it.
    pub answered: Option<String>,
}

/// A clock answering the current time, UTC, as fixed-width text to the microsecond
/// (`2026-10-28T02:31:54.123456Z`), so two stamps compare as text. A test can set it ([`crate::Design::set_clock`]).
pub type Clock = Arc<dyn Fn() -> String + Send + Sync>;

/// The system clock, in the stamp format.
pub(crate) fn system_clock() -> Clock {
    Arc::new(|| {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default();
        format_stamp_time(now.as_secs() as i64, now.subsec_micros())
    })
}

/// Seconds since 1970-01-01 and microseconds, as `YYYY-MM-DDTHH:MM:SS.ffffffZ`.
pub fn format_stamp_time(secs: i64, micros: u32) -> String {
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let date = schema::dates::civil_from_days(days);
    format!(
        "{date}T{:02}:{:02}:{:02}.{micros:06}Z",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

/// A time as [`format_stamp_time`] writes one, back to seconds since 1970-01-01 and microseconds; `None` for any
/// other text, a date that is no day included.
fn read_stamp_time(text: &str) -> Option<(i64, u32)> {
    let bytes = text.as_bytes();
    let marks = [(10, b'T'), (13, b':'), (16, b':'), (19, b'.'), (26, b'Z')];
    if bytes.len() != 27 || marks.iter().any(|(at, mark)| bytes[*at] != *mark) {
        return None;
    }
    let number = |from: usize, to: usize| -> Option<i64> {
        let digits = text.get(from..to)?;
        digits
            .bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| digits.parse::<i64>().ok())
            .flatten()
    };
    let days = schema::dates::parse_day(text.get(..10)?)?;
    let (hours, minutes, seconds) = (number(11, 13)?, number(14, 16)?, number(17, 19)?);
    let micros = u32::try_from(number(20, 26)?).ok()?;
    let secs = days * 86_400 + hours * 3600 + minutes * 60 + seconds;
    // Read back the same, it is a time this module would have written.
    (format_stamp_time(secs, micros) == text).then_some((secs, micros))
}

/// Whether `text` is a time as this module writes one. Of the times a file brings, only such a one is believed
/// for a record's words or its answer ([`stamps_for_import`]).
pub(crate) fn is_stamp_time(text: &str) -> bool {
    read_stamp_time(text).is_some()
}

/// The time a write gives a record's words or its answer: the later of the clock and one microsecond past
/// `newest`, the newest such time the design holds. So neither time goes back, or stands still, when the clock
/// does, or when a file brought a time from a clock that runs ahead.
// `newest` is a time this module wrote, or one a file brought that reads as one, but for a design whose clock a
// test set to other text: there the later of the two texts is taken, and two writes may share it.
pub(crate) fn later_than(newest: Option<&str>, clock: &str) -> String {
    let Some(newest) = newest else {
        return clock.to_string();
    };
    let Some((secs, micros)) = read_stamp_time(newest) else {
        return clock.max(newest).to_string();
    };
    let past = if micros == 999_999 {
        format_stamp_time(secs + 1, 0)
    } else {
        format_stamp_time(secs, micros + 1)
    };
    if clock > past.as_str() {
        clock.to_string()
    } else {
        past
    }
}

// The value's first byte says which parts follow. A value written before the two newer times has neither of
// their bits, and reads as it always did.
const IMPORTED: u8 = 0b0_0001;
const HAS_CREATED: u8 = 0b0_0010;
const HAS_CHANGED: u8 = 0b0_0100;
const HAS_WORDS: u8 = 0b0_1000;
const HAS_ANSWERED: u8 = 0b1_0000;

/// A record's stored value: its stamps, then its properties as one MessagePack map.
///
/// The stamps are one byte of flags (imported; a creation time follows; a change time follows; a words time
/// follows; an answer time follows), then each time present, in that order, as a 2-byte length, high byte first,
/// and its text.
pub(crate) fn encode_record(
    stamps: &Stamps,
    properties: &Properties,
) -> Result<Vec<u8>, GraphError> {
    let mut out = Vec::with_capacity(64);
    let mut flags = 0u8;
    if stamps.origin == StampOrigin::Imported {
        flags |= IMPORTED;
    }
    if stamps.created.is_some() {
        flags |= HAS_CREATED;
    }
    if stamps.changed.is_some() {
        flags |= HAS_CHANGED;
    }
    if stamps.words.is_some() {
        flags |= HAS_WORDS;
    }
    if stamps.answered.is_some() {
        flags |= HAS_ANSWERED;
    }
    out.push(flags);
    let times = [
        &stamps.created,
        &stamps.changed,
        &stamps.words,
        &stamps.answered,
    ];
    for time in times.into_iter().flatten() {
        let len = u16::try_from(time.len())
            .map_err(|_| GraphError::Storage("a stamp longer than 65,535 bytes".to_string()))?;
        out.extend_from_slice(&len.to_be_bytes());
        out.extend_from_slice(time.as_bytes());
    }
    rmp_serde::encode::write(&mut out, properties)
        .map_err(|e| GraphError::Storage(format!("a record's properties do not write: {e}")))?;
    Ok(out)
}

fn unreadable() -> GraphError {
    GraphError::Storage("a stored record's value does not read".to_string())
}

/// The stamps at the front of a record's value, and the bytes of its properties after them.
pub(crate) fn decode_stamps(bytes: &[u8]) -> Result<(Stamps, &[u8]), GraphError> {
    let (&flags, mut rest) = bytes.split_first().ok_or_else(unreadable)?;
    let mut take = |present: bool| -> Result<Option<String>, GraphError> {
        if !present {
            return Ok(None);
        }
        if rest.len() < 2 {
            return Err(unreadable());
        }
        let len = usize::from(u16::from_be_bytes([rest[0], rest[1]]));
        let text = rest.get(2..2 + len).ok_or_else(unreadable)?;
        let text = String::from_utf8(text.to_vec()).map_err(|_| unreadable())?;
        rest = &rest[2 + len..];
        Ok(Some(text))
    };
    let created = take(flags & HAS_CREATED != 0)?;
    let changed = take(flags & HAS_CHANGED != 0)?;
    let words = take(flags & HAS_WORDS != 0)?;
    let answered = take(flags & HAS_ANSWERED != 0)?;
    let origin = if flags & IMPORTED != 0 {
        StampOrigin::Imported
    } else {
        StampOrigin::Written
    };
    Ok((
        Stamps {
            created,
            changed,
            words,
            answered,
            origin,
        },
        rest,
    ))
}

/// A record's stored value back to its stamps and properties.
pub(crate) fn decode_record(bytes: &[u8]) -> Result<(Stamps, Properties), GraphError> {
    let (stamps, rest) = decode_stamps(bytes)?;
    Ok((stamps, decode_properties(rest)?))
}

/// A link's stored value, or a record's after its stamps: one MessagePack map.
pub(crate) fn decode_properties(bytes: &[u8]) -> Result<Properties, GraphError> {
    rmp_serde::from_slice(bytes)
        .map_err(|e| GraphError::Storage(format!("stored properties do not read: {e}")))
}

/// A link's stored value.
pub(crate) fn encode_properties(properties: &Properties) -> Result<Vec<u8>, GraphError> {
    rmp_serde::to_vec(properties)
        .map_err(|e| GraphError::Storage(format!("a link's properties do not write: {e}")))
}

/// Whether a record's words differ between two property maps: the values of its type's full-text properties, as
/// `schema` names them. `graph` names none.
pub(crate) fn words_changed(
    schema: &schema::Schema,
    record_type: &str,
    before: &Properties,
    after: &Properties,
) -> bool {
    schema
        .fulltext_properties(record_type)
        .unwrap_or_default()
        .iter()
        .any(|property| before.get(property) != after.get(property))
}

/// The stamps an ordinary write gives a record, from what it had (`old`) and whether its properties changed.
/// `words` is the time for its words, given when the write makes the record or changes one of its full-text
/// properties ([`later_than`]), and not otherwise.
///
/// - A new record gets both older times now, and its words time.
/// - A write that changes nothing keeps the stamps it had.
/// - A write that changes something keeps the created time and writes a new changed time. It writes a new words
///   time when it changed the record's words, and keeps the one it had when it did not: a status, a link or a
///   property that is not full-text leaves the words time alone. The answer time is kept either way.
// A change keeps the created time, but for a record whose times came with an import (detailed design 3, section 3).
// As reflow2 0.105.0 does, an imported creation time is never turned into one this store vouches for: with one
// origin for both times, an ordinary write that changes an imported record drops the imported creation time, and
// the record reads as written here. The origin is of the two older times: the two newer are kept whatever it is,
// since a file's are believed only when they read as times and the design's newest is raised to them.
pub(crate) fn stamps_for_write(
    old: Option<&Stamps>,
    changed: bool,
    now: &str,
    words: Option<String>,
) -> Stamps {
    match old {
        None => Stamps {
            created: Some(now.to_string()),
            changed: Some(now.to_string()),
            words,
            answered: None,
            origin: StampOrigin::Written,
        },
        Some(old) if !changed => old.clone(),
        Some(old) => Stamps {
            created: match old.origin {
                StampOrigin::Written => old.created.clone(),
                StampOrigin::Imported => None,
            },
            changed: Some(now.to_string()),
            words: words.or_else(|| old.words.clone()),
            answered: old.answered.clone(),
            origin: StampOrigin::Written,
        },
    }
}

/// The stamps an import gives a record: the times it brings, marked imported. Bringing none keeps the stamps of a
/// record whose properties did not change, as reflow2's import did; otherwise the record has neither older time.
///
/// The two newer times are read apart from the older two, so that nothing owed is lost to a file that does not
/// know them. `words_changed` says the import changed a full-text property of a record the design held, and
/// `later` answers the time a write here would give ([`later_than`]).
///
/// - An import that changes the words of a record the design held is a change of words made now: the record gets
///   a new words time whatever the file states, so an item the design holds that answered the earlier words reads
///   owed.
/// - Otherwise a words time the file brings is kept when it reads as a time ([`is_stamp_time`]); one that does not
///   is not believed, and the record's words are taken as changed now.
/// - A file that brings no words time leaves a record the design held with the one it had; a record new to the
///   design gets none.
/// - An answer time the file brings is kept when it reads as a time, and dropped when it does not. A file that
///   brings none leaves the one the record had.
pub(crate) fn stamps_for_import(
    old: Option<&Stamps>,
    changed: bool,
    brought: Option<&ImportedTimes>,
    words_changed: bool,
    later: &mut dyn FnMut() -> String,
) -> Stamps {
    if brought.is_none()
        && !changed
        && let Some(old) = old
    {
        return old.clone();
    }
    let words = match brought.and_then(|times| times.words.as_deref()) {
        // The words of a record the design held changed here and now, whatever time the file states.
        _ if words_changed => Some(later()),
        Some(time) if is_stamp_time(time) => Some(time.to_string()),
        Some(_) => Some(later()),
        None => old.and_then(|old| old.words.clone()),
    };
    let answered = match brought.and_then(|times| times.answered.as_deref()) {
        Some(time) => is_stamp_time(time).then(|| time.to_string()),
        None => old.and_then(|old| old.answered.clone()),
    };
    Stamps {
        created: brought.and_then(|times| times.created.clone()),
        changed: brought.and_then(|times| times.changed.clone()),
        words,
        answered,
        origin: StampOrigin::Imported,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Value;

    #[test]
    fn the_time_format_is_fixed_width_utc_to_the_microsecond() {
        assert_eq!(format_stamp_time(0, 0), "1970-01-01T00:00:00.000000Z");
        assert_eq!(
            format_stamp_time(1_798_000_000, 123_456),
            "2026-12-23T04:26:40.123456Z"
        );
        assert_eq!(system_clock()().len(), "1970-01-01T00:00:00.000000Z".len());
    }

    #[test]
    fn a_record_value_reads_back_with_and_without_each_time() {
        let mut props = Properties::new();
        props.insert("name".into(), Value::from("Auth"));
        props.insert("score".into(), Value::Float(0.5));
        props.insert("count".into(), Value::Int(-3));
        let time = |day: u8| Some(format!("2026-01-{day:02}T00:00:00.000000Z"));
        for (created, changed, words, answered, origin) in [
            (time(1), time(2), None, None, StampOrigin::Written),
            (
                None,
                Some("x".to_string()),
                None,
                None,
                StampOrigin::Imported,
            ),
            (None, None, None, None, StampOrigin::Imported),
            (time(1), time(2), time(3), None, StampOrigin::Written),
            (time(1), time(2), None, time(4), StampOrigin::Written),
            (time(1), time(2), time(3), time(4), StampOrigin::Written),
            (None, None, time(3), time(4), StampOrigin::Imported),
        ] {
            let stamps = Stamps {
                created,
                changed,
                words,
                answered,
                origin,
            };
            let bytes = encode_record(&stamps, &props).unwrap();
            assert_eq!(decode_record(&bytes).unwrap(), (stamps, props.clone()));
        }
    }

    /// The value of a record as it was stored before the two newer times: one byte of flags with neither of their
    /// bits, the two older times, the properties.
    fn stored_before(created: &str, changed: &str, props: &Properties) -> Vec<u8> {
        let mut out = vec![HAS_CREATED | HAS_CHANGED];
        for time in [created, changed] {
            out.extend_from_slice(&u16::try_from(time.len()).unwrap().to_be_bytes());
            out.extend_from_slice(time.as_bytes());
        }
        rmp_serde::encode::write(&mut out, props).unwrap();
        out
    }

    #[test]
    fn a_value_stored_before_the_two_newer_times_reads_with_neither_and_is_written_the_same() {
        let mut props = Properties::new();
        props.insert("name".into(), Value::from("Auth"));
        let (created, changed) = ("2026-01-01T00:00:00.000000Z", "2026-01-02T00:00:00.000000Z");
        let before = stored_before(created, changed, &props);
        let (stamps, read) = decode_record(&before).unwrap();
        assert_eq!(read, props);
        assert_eq!(
            stamps,
            Stamps {
                created: Some(created.into()),
                changed: Some(changed.into()),
                words: None,
                answered: None,
                origin: StampOrigin::Written,
            }
        );
        // With neither newer time the value is byte for byte what it was.
        assert_eq!(encode_record(&stamps, &props).unwrap(), before);
    }

    #[test]
    fn each_newer_time_adds_its_length_and_two_bytes_to_a_records_value() {
        let mut props = Properties::new();
        props.insert("name".into(), Value::from("Auth"));
        let time = "2026-01-03T00:00:00.000000Z".to_string();
        let mut stamps = Stamps {
            created: Some(time.clone()),
            changed: Some(time.clone()),
            words: None,
            answered: None,
            origin: StampOrigin::Written,
        };
        let neither = encode_record(&stamps, &props).unwrap().len();
        stamps.words = Some(time.clone());
        let one = encode_record(&stamps, &props).unwrap().len();
        stamps.answered = Some(time);
        let both = encode_record(&stamps, &props).unwrap().len();
        assert_eq!((one - neither, both - one), (29, 29));
    }

    #[test]
    fn an_ordinary_change_keeps_a_written_creation_time_and_drops_an_imported_one() {
        let written = stamps_for_write(None, true, "t1", Some("w1".into()));
        assert_eq!(written.created.as_deref(), Some("t1"));
        assert_eq!(stamps_for_write(Some(&written), false, "t2", None), written);
        let changed = stamps_for_write(Some(&written), true, "t2", None);
        assert_eq!(
            (changed.created.as_deref(), changed.changed.as_deref()),
            (Some("t1"), Some("t2"))
        );
        let imported = stamps_for_import(
            None,
            true,
            Some(&ImportedTimes {
                created: Some("t0".into()),
                changed: Some("t0".into()),
                ..ImportedTimes::default()
            }),
            false,
            &mut || unreachable!("a file that brings no newer time asks for none"),
        );
        assert_eq!(imported.origin, StampOrigin::Imported);
        assert_eq!((&imported.words, &imported.answered), (&None, &None));
        let after = stamps_for_write(Some(&imported), true, "t3", None);
        assert_eq!(after.created, None);
        assert_eq!(after.origin, StampOrigin::Written);
    }

    #[test]
    fn an_ordinary_write_gives_a_new_record_its_words_time_and_moves_it_only_when_told() {
        let made = stamps_for_write(None, true, "t1", Some("w1".into()));
        assert_eq!(
            (made.words.as_deref(), made.answered.as_deref()),
            (Some("w1"), None)
        );
        // A change that is not of its words keeps the words time; one that is takes the new one. The answer time
        // is kept by both.
        let mut answered = made.clone();
        answered.answered = Some("a1".into());
        let status_only = stamps_for_write(Some(&answered), true, "t2", None);
        assert_eq!(
            (
                status_only.changed.as_deref(),
                status_only.words.as_deref(),
                status_only.answered.as_deref()
            ),
            (Some("t2"), Some("w1"), Some("a1"))
        );
        let reworded = stamps_for_write(Some(&answered), true, "t3", Some("w3".into()));
        assert_eq!(
            (reworded.words.as_deref(), reworded.answered.as_deref()),
            (Some("w3"), Some("a1"))
        );
    }

    #[test]
    fn only_a_time_written_as_this_module_writes_one_reads_as_one() {
        for good in [
            "1970-01-01T00:00:00.000000Z",
            "2026-12-17T23:59:59.999999Z",
            "2028-02-29T12:00:00.000001Z",
        ] {
            assert!(is_stamp_time(good), "{good}");
        }
        for bad in [
            "",
            "t1",
            "2026-12-17",
            "2026-12-17T09:00:00Z",
            "2026-12-17T09:00:00.000000",
            "2026-12-17 09:00:00.000000Z",
            "2026-02-31T09:00:00.000000Z",
            "2026-12-17T24:00:00.000000Z",
            "2026-12-17T09:60:00.000000Z",
            "2026-12-17T09:00:00.00000xZ",
            "2026-12-17T09:00:00.+00000Z",
        ] {
            assert!(!is_stamp_time(bad), "{bad}");
        }
    }

    #[test]
    fn a_newer_time_is_the_later_of_the_clock_and_one_microsecond_past_the_newest_held() {
        let newest = "2026-12-17T09:00:00.000005Z";
        // Nothing held yet: the clock.
        assert_eq!(later_than(None, newest), newest);
        // The clock ahead: the clock.
        assert_eq!(
            later_than(Some(newest), "2026-12-17T09:00:01.000000Z"),
            "2026-12-17T09:00:01.000000Z"
        );
        // The clock at the newest, a microsecond past it, or behind it: one microsecond past the newest.
        for clock in [
            newest,
            "2026-12-17T09:00:00.000006Z",
            "2026-12-17T08:00:00.000000Z",
            "2020-01-01T00:00:00.000000Z",
        ] {
            assert_eq!(
                later_than(Some(newest), clock),
                "2026-12-17T09:00:00.000006Z"
            );
        }
        // The last microsecond of a second, a day and a year carries over.
        assert_eq!(
            later_than(
                Some("2026-12-31T23:59:59.999999Z"),
                "2026-01-01T00:00:00.000000Z"
            ),
            "2027-01-01T00:00:00.000000Z"
        );
        // A clock a test set to text that is no time: the later text.
        assert_eq!(later_than(Some("t1"), "t2"), "t2");
        assert_eq!(later_than(Some("t2"), "t1"), "t2");
    }

    #[test]
    fn an_import_believes_a_newer_time_only_when_it_reads_as_one_and_keeps_what_the_record_had() {
        let time = |second: u8| format!("2026-12-17T09:00:{second:02}.000000Z");
        let brought = |words: Option<&str>, answered: Option<&str>| ImportedTimes {
            created: Some("2026-01-01".into()),
            changed: None,
            words: words.map(str::to_string),
            answered: answered.map(str::to_string),
        };
        let mut asked = 0;
        let mut later = || {
            asked += 1;
            "2026-12-17T10:00:00.000000Z".to_string()
        };
        // Both read as times: kept as the file states them, and the older two as given.
        let both = stamps_for_import(
            None,
            true,
            Some(&brought(Some(&time(1)), Some(&time(2)))),
            false,
            &mut later,
        );
        assert_eq!(
            (both.created.as_deref(), both.words, both.answered),
            (Some("2026-01-01"), Some(time(1)), Some(time(2)))
        );
        // Neither reads as a time: the words are taken as changed now, and the answer is dropped.
        let neither = stamps_for_import(
            None,
            true,
            Some(&brought(Some("yesterday"), Some("2026-12-17"))),
            false,
            &mut later,
        );
        assert_eq!(
            (neither.words.as_deref(), neither.answered),
            (Some("2026-12-17T10:00:00.000000Z"), None)
        );
        // A file that knows neither: a record new to the design gets none.
        let new = stamps_for_import(None, true, Some(&brought(None, None)), false, &mut later);
        assert_eq!((new.words, new.answered), (None, None));
        // A record the design held keeps what it had, whether the file brings the older times or none.
        let held = Stamps {
            created: Some(time(0)),
            changed: Some(time(0)),
            words: Some(time(3)),
            answered: Some(time(4)),
            origin: StampOrigin::Written,
        };
        for file in [Some(brought(None, None)), None] {
            let kept = stamps_for_import(Some(&held), true, file.as_ref(), false, &mut later);
            assert_eq!(
                (kept.words, kept.answered, kept.origin),
                (Some(time(3)), Some(time(4)), StampOrigin::Imported)
            );
            // Its words changed by the import: a new words time, and the answer kept.
            let reworded = stamps_for_import(Some(&held), true, file.as_ref(), true, &mut later);
            assert_eq!(
                (reworded.words.as_deref(), reworded.answered),
                (Some("2026-12-17T10:00:00.000000Z"), Some(time(4)))
            );
        }
        // Its words changed by an import whose file states an earlier words time: the change is made now, so the
        // file's time is not taken and what answered the earlier words reads owed. The file's answer time is kept.
        let stated = brought(Some(&time(1)), Some(&time(2)));
        let reworded = stamps_for_import(Some(&held), true, Some(&stated), true, &mut later);
        assert_eq!(
            (reworded.words.as_deref(), reworded.answered),
            (Some("2026-12-17T10:00:00.000000Z"), Some(time(2)))
        );
        // The same file over the same record with its words as they were: the file's times, as stated.
        let same_words = stamps_for_import(Some(&held), true, Some(&stated), false, &mut later);
        assert_eq!(
            (same_words.words, same_words.answered),
            (Some(time(1)), Some(time(2)))
        );
        // Nothing brought and nothing changed: the stamps it had, as before.
        assert_eq!(
            stamps_for_import(Some(&held), false, None, false, &mut later),
            held
        );
        // A new time was asked for four times: the time that did not read as one, and each record reworded.
        assert_eq!(asked, 4);
    }
}
