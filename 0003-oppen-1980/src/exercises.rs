//! Exercises for course 0003.

#![allow(dead_code, unused_variables, unused_imports)]

use crate::{Printer, Token};

// ----- EASY -----------------------------------------------------------------

/// Use the [`Printer`] interface to format `if c then t else e` so that:
///
///   - flat:   `if c then t else e`
///   - broken:
///     ```text
///     if c
///     then t
///     else e
///     ```
pub fn easy_if_then_else(c: &str, t: &str, e: &str, width: i32) -> String {
    todo!("scan a sequence of tokens through Printer and call finish")
}

// ----- MEDIUM ---------------------------------------------------------------

/// Format a function call `f(a1, a2, ..., an)` using an *inconsistent*
/// group, so that some arguments may stay on the first line and the rest
/// move to subsequent lines.
pub fn medium_call_inconsistent(f: &str, args: &[&str], width: i32) -> String {
    todo!("emit BeginInconsistent and per-argument BREAKs")
}

// ----- HARD -----------------------------------------------------------------

/// Implement a simple block formatter. Given a sequence of statements (each
/// is a string) format them as:
///
///   - flat:   `{ s1; s2; s3 }`
///   - broken:
///     ```text
///     {
///       s1;
///       s2;
///       s3
///     }
///     ```
///
/// Use a *consistent* group so that the choice flips for the entire block.
pub fn hard_block(stmts: &[&str], width: i32) -> String {
    todo!()
}
