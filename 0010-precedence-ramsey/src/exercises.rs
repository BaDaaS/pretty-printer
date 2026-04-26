//! Exercises for course 0010.

#![allow(dead_code, unused_variables, unused_imports, clippy::ptr_arg)]

use crate::{Assoc, Expr, OpInfo};

// ----- EASY -----------------------------------------------------------------

/// Implement the *minimum-parens* check: given two adjacent operators
/// `outer` and `inner`, return whether parentheses are needed around
/// `inner` when it appears on the given `side` of `outer`.
pub fn easy_needs_parens_outer_inner(
    outer: OpInfo,
    inner: OpInfo,
    side: crate::tests_helpers::Side,
) -> bool {
    todo!()
}

// ----- MEDIUM ---------------------------------------------------------------

/// **LeetCode-style.** *Reconstruct expression with minimum parens.*
///
/// Given an [`Expr`], return the canonical string with the minimum number
/// of parentheses such that the original tree is recovered when re-parsed.
/// (You may use [`crate::unparse`] as a starting point.)
pub fn medium_canonicalise(e: &Expr) -> String {
    todo!()
}

// ----- HARD -----------------------------------------------------------------

/// **Mixed prefix and infix.** Render `-x ^ 2`. Most languages parse this
/// as `-(x ^ 2)` because `^` binds tighter than unary `-`. Build the
/// expression `Prefix("neg", Infix(x, "^", 2))` and verify
/// [`crate::unparse`] returns `-x ^ 2` (no parens). Then build
/// `Infix(Prefix("neg", x), "^", 2)` and verify it returns `(-x) ^ 2`.
pub fn hard_unary_minus_power_no_parens() -> String {
    todo!()
}

pub fn hard_unary_minus_power_needs_parens() -> String {
    todo!()
}
