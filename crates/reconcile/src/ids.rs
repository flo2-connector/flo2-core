//! A drift event's id, fixed by what it is about (interface 17, rule 6; detailed design 14, choice E5): `drift:`
//! and 16 hex digits of the hash reflow2 makes an id with, which is held once in `schema` and handed on by `graph`.
//!
//! Drawn from reflow2 0.105.0 `crates/reflow2-core/src/drift.rs` (`drift_event_id`) and `verify.rs`
//! (`verification_event_id`).

use graph::fnv1a;

/// The id of a file's drift event: made from the divergence's kind, the file's id and, for a changed checksum, the
/// checksum seen, so a later change to another content is another event.
pub(crate) fn file_event_id(kind: &str, artifact_id: &str, checksum_seen: Option<&str>) -> String {
    format!(
        "drift:{:016x}",
        fnv1a(&format!(
            "{kind}|{artifact_id}|{}",
            checksum_seen.unwrap_or("")
        ))
    )
}

/// The id of a run's drift event: made from the check's id, what the design recorded and what the run reported,
/// so the same pair seen again is the same event and another pair is another (reflow2's `verification_event_id`).
pub(crate) fn run_event_id(verification_id: &str, declared: &str, observed: &str) -> String {
    format!(
        "drift:{:016x}",
        fnv1a(&format!(
            "status_mismatch|{verification_id}|{declared}|{observed}"
        ))
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ids reflow2 0.105.0 gave, captured from its program on 2026-12-15 on designs made for the purpose.
    #[test]
    fn a_files_drift_event_has_the_id_reflow2_gave_the_same_divergence() {
        assert_eq!(
            file_event_id("undocumented_addition", "art:x", None),
            "drift:74bb1cf03bb293b8"
        );
        assert_eq!(
            file_event_id("understated", "art:more", None),
            "drift:05f96ee61576cf26"
        );
        let b = format!("sha256:{}", "b".repeat(64));
        let c = format!("sha256:{}", "c".repeat(64));
        assert_eq!(
            file_event_id("checksum_change", "art:changed", Some(&b)),
            "drift:f2d2896479dc5657"
        );
        assert_eq!(
            file_event_id("checksum_change", "art:changed", Some(&c)),
            "drift:f563a8498ad0b717"
        );
    }
}
