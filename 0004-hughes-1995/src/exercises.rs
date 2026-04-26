//! Exercises for course 0004.

#![allow(dead_code, unused_variables, unused_imports)]

use crate::Doc;

// ----- EASY -----------------------------------------------------------------

/// Implement `punctuate(p, xs)`: insert `p` between consecutive elements
/// (the analogue of `intersperse` from course 0002 in the Hughes algebra).
pub fn easy_punctuate(p: Doc, xs: Vec<Doc>) -> Doc {
    todo!()
}

// ----- MEDIUM ---------------------------------------------------------------

/// `fcat`: like [`crate::sep`] but joins horizontally with no separator,
/// falling back to vertical when the horizontal layout would not fit.
pub fn medium_fcat(xs: Vec<Doc>) -> Doc {
    todo!()
}

// ----- HARD -----------------------------------------------------------------

/// State and (informally) prove the Hughes choice law:
///
///   `choice(a, b)` is sound iff `flatten(a) = flatten(b)`,
///
/// where `flatten` removes all line breaks. Encode an executable check:
/// given two `Doc`s, return `Ok(())` if they have the same flat layout and
/// `Err` describing the difference otherwise. Use this to validate any
/// `Choice` in [`crate::sep`] and friends.
pub fn hard_check_choice_law(a: &Doc, b: &Doc) -> Result<(), String> {
    todo!()
}
