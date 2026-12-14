// From reflow2 0.105.0 crates/reflow2-core/src/foundation/store/engine/stamps.rs: the clock, the time format and the
// reserved names kept; the seal and its key not carried (decided 2026-12-02); the stamps moved out of the property map
// to the front of the record's value (choice G2).
//! The times written on a record, and which kind of batch wrote them (choice G2).
//!
//! A record's stored value starts with its stamps: when it was created, when it last changed, and whether those
//! were written by an ordinary batch or came with an import. The properties follow, as one MessagePack map with
//! its names sorted (`schema`'s choice S4), so the property map holds exactly what the caller wrote.

use std::sync::Arc;

use crate::{GraphError, Properties};

/// The reserved name of a record's creation time. A caller's write naming it is refused (interface 3, rule 9).
pub const STAMP_CREATED: &str = "server_created_at";
/// The reserved name of the time a record last changed.
pub const STAMP_CHANGED: &str = "server_changed_at";
/// reflow2's reserved name for the seal over both times. No seal is kept (decided 2026-12-02); the name stays
/// reserved, so a write naming it is refused as in reflow2.
pub(crate) const STAMP_SEAL: &str = "server_seal";
/// Every reserved stamp name.
pub const STAMP_NAMES: [&str; 3] = [STAMP_CREATED, STAMP_CHANGED, STAMP_SEAL];

/// When a record was created and last changed, and whether by an ordinary batch or an import.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stamps {
    /// When the record was created, if that was recorded.
    pub created: Option<String>,
    /// When its properties last changed, if that was recorded.
    pub changed: Option<String>,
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

// The value's first byte says which parts follow.
const IMPORTED: u8 = 0b001;
const HAS_CREATED: u8 = 0b010;
const HAS_CHANGED: u8 = 0b100;

/// A record's stored value: its stamps, then its properties as one MessagePack map.
///
/// The stamps are one byte of flags (imported; a creation time follows; a change time follows), then each time
/// present as a 2-byte length, high byte first, and its text.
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
    out.push(flags);
    for time in [&stamps.created, &stamps.changed].into_iter().flatten() {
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
    let origin = if flags & IMPORTED != 0 {
        StampOrigin::Imported
    } else {
        StampOrigin::Written
    };
    Ok((
        Stamps {
            created,
            changed,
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

/// The stamps an ordinary write gives a record, from what it had (`old`) and whether its properties changed.
///
/// - A new record gets both times now.
/// - A write that changes nothing keeps the stamps it had.
/// - A write that changes something keeps the created time and writes a new changed time.
// DESIGN-QUESTION: detailed design 3 says a change "keeps the created time", and says nothing of a record whose times
// came with an import. reflow2 0.105.0 never turns an imported creation time into one this store vouches for: a changed
// record whose stamp it did not record keeps no creation time. With one origin for both times, that is kept here: an
// ordinary write that changes an imported record drops the imported creation time, and the record reads as written here.
pub(crate) fn stamps_for_write(old: Option<&Stamps>, changed: bool, now: &str) -> Stamps {
    match old {
        None => Stamps {
            created: Some(now.to_string()),
            changed: Some(now.to_string()),
            origin: StampOrigin::Written,
        },
        Some(old) if !changed => old.clone(),
        Some(old) => Stamps {
            created: match old.origin {
                StampOrigin::Written => old.created.clone(),
                StampOrigin::Imported => None,
            },
            changed: Some(now.to_string()),
            origin: StampOrigin::Written,
        },
    }
}

/// The stamps an import gives a record: the times it brings, marked imported. Bringing none keeps the stamps of a
/// record whose properties did not change, as reflow2's import did; otherwise the record has no times.
pub(crate) fn stamps_for_import(
    old: Option<&Stamps>,
    changed: bool,
    brought: Option<&ImportedTimes>,
) -> Stamps {
    match (brought, old) {
        (Some(times), _) => Stamps {
            created: times.created.clone(),
            changed: times.changed.clone(),
            origin: StampOrigin::Imported,
        },
        (None, Some(old)) if !changed => old.clone(),
        (None, _) => Stamps {
            created: None,
            changed: None,
            origin: StampOrigin::Imported,
        },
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
        for stamps in [
            Stamps {
                created: Some("2026-01-01T00:00:00.000000Z".into()),
                changed: Some("2026-01-02T00:00:00.000000Z".into()),
                origin: StampOrigin::Written,
            },
            Stamps {
                created: None,
                changed: Some("x".into()),
                origin: StampOrigin::Imported,
            },
            Stamps {
                created: None,
                changed: None,
                origin: StampOrigin::Imported,
            },
        ] {
            let bytes = encode_record(&stamps, &props).unwrap();
            assert_eq!(decode_record(&bytes).unwrap(), (stamps, props.clone()));
        }
    }

    #[test]
    fn an_ordinary_change_keeps_a_written_creation_time_and_drops_an_imported_one() {
        let written = stamps_for_write(None, true, "t1");
        assert_eq!(written.created.as_deref(), Some("t1"));
        assert_eq!(stamps_for_write(Some(&written), false, "t2"), written);
        let changed = stamps_for_write(Some(&written), true, "t2");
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
            }),
        );
        assert_eq!(imported.origin, StampOrigin::Imported);
        let after = stamps_for_write(Some(&imported), true, "t3");
        assert_eq!(after.created, None);
        assert_eq!(after.origin, StampOrigin::Written);
    }
}
