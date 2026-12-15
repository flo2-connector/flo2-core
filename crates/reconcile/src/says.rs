//! What the kinds say: the answers a comparison needs and may not work out for itself, because the rule belongs to
//! a kind (interface 17, section 3; detailed design 14, choice E3). The handler makes them from `kinds`; a test
//! makes them from three small functions.

use crate::Failed;

/// The three answers of `kinds` a comparison of the registered files asks for.
pub trait WhatTheKindsSay {
    /// Whether an accepted decision has withdrawn the record `id`. Asked only for a file reported absent.
    fn withdrawn(&self, id: &str) -> Result<bool, Failed>;

    /// The one form of a checksum, as sent or as stored: the form two checksums are compared in, and that a drift
    /// event's id is made from.
    fn one_form(&self, checksum: &str) -> String;

    /// Whether two checksums in that form are the same content. A shortened digest agrees with the whole one.
    fn agree(&self, a: &str, b: &str) -> bool;
}
