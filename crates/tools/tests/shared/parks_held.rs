//! reflow2's parking sentence as flo2-core gives it, shared by the comparisons that meet it: the gap checks' and the
//! defect checks'.

/// reflow2's sentence on how to park a finding, as flo2-core gives it: without `swept.parked`, a field of
/// `detect_defects`, which flo2-core does not keep (interface 10, rule 7 and section 8). The clause on
/// `closure_report` was held until that tool was served and is back (build 5 step 9).
pub const PARKS_HELD: [(&str, &str); 1] = [(
    "records it as parked, and it is then counted in `swept.parked` rather than listed as open.",
    "records it as parked, and it is then no longer listed as open.",
)];
