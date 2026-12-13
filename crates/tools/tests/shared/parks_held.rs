//! reflow2's parking sentence as flo2-core gives it, shared by the comparisons that meet it: the gap checks' and the
//! defect checks'.

/// reflow2's sentence on how to park a finding, as flo2-core gives it: without `swept.parked`, a field of
/// `detect_defects`, which flo2-core does not keep, and with the clause on `closure_report` held until that tool is
/// served (the owner's word of 2026-12-13; interface 10, rule 7 and section 8).
pub const PARKS_HELD: [(&str, &str); 2] = [
    (
        "records it as parked, and it is then counted in `swept.parked` rather than listed as open.",
        "records it as parked, and it is then no longer listed as open.",
    ),
    (
        "unlinked_intent, unreviewed_ideas, unsatisfied_requirement — and by closure_report's traceability leg, which \
         counts a parked requirement as parked, never as a hole.",
        "unlinked_intent, unreviewed_ideas, unsatisfied_requirement.",
    ),
];
