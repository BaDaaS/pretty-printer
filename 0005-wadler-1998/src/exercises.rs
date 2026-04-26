//! Exercises for course 0005.

#![allow(dead_code, unused_variables, unused_imports)]

use crate::Doc;

// ----- EASY -----------------------------------------------------------------

/// A "soft" line: a space when flat, a newline when broken. (In Wadler's
/// notation `softline = group(line)`.) Implement it.
pub fn easy_softline() -> Doc {
    todo!()
}

// ----- MEDIUM ---------------------------------------------------------------

/// `sep(xs)`: "fits-on-one-line-or-vertical". The same combinator as in
/// course 0004, but expressed in Wadler's algebra. Use [`crate::group`]
/// and a [`crate::line`] separator.
pub fn medium_sep(xs: Vec<Doc>) -> Doc {
    todo!()
}

// ----- HARD -----------------------------------------------------------------

/// Bernardy's [Bernardy2017] greedy counterexample. Construct a `Doc` that
/// fits in 30 columns under an *optimal* layout but does *not* fit under
/// Wadler's greedy `best`. Return the document.
///
/// Hint: nest two groups so that the outer group can pick "broken" and
/// thereby bring the inner group within budget, but the greedy choice
/// commits the outer group to "flat" too early.
pub fn hard_greedy_counterexample() -> Doc {
    todo!()
}
