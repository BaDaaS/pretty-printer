//! Exercises for course 0001.

#![allow(dead_code, unused_variables)]

use crate::Expr;

// ----- EASY -----------------------------------------------------------------

/// Return `true` if `e` would print to a string of at most `width` columns
/// using the naive [`Display`] impl. For now you may use the existing
/// implementation; you do not have to write a measurement function.
pub fn easy_fits(e: &Expr, width: usize) -> bool {
    todo!("use Expr::to_string and compare lengths")
}

// ----- MEDIUM ---------------------------------------------------------------

/// A smarter naive printer: emit a line break before each operand whenever
/// the rendered subexpression would exceed `width`. Otherwise stay on one
/// line. This is the "obvious" approach; we will see in course 0002 why it
/// is still wrong.
pub fn medium_break_when_too_wide(e: &Expr, width: usize) -> String {
    todo!("recurse over Expr; choose flat or broken layout per node")
}

// ----- HARD -----------------------------------------------------------------

/// Demonstrate that the naive `break-when-too-wide` printer is *not*
/// idempotent: find an `Expr` and a `width` such that re-parsing the output
/// (you may assume a parser exists) and re-printing yields a different
/// string than the first printing. Return such a counterexample.
///
/// Hint: think about how the broken layout adds parentheses or spaces that
/// the second pass would handle differently.
pub fn hard_idempotence_counterexample() -> (Expr, usize) {
    todo!("construct a small Expr that exposes a non-idempotent behaviour")
}
