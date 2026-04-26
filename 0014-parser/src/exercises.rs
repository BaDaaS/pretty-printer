//! Exercises for course 0014.

#![allow(dead_code, unused_variables, unused_imports, clippy::ptr_arg)]

use crate::{parse, Expr, Kind, Type};

// ----- EASY -----------------------------------------------------------------

/// Parse `\\x. x` and return the parameter name.
pub fn easy_id_param() -> String {
    todo!()
}

// ----- MEDIUM ---------------------------------------------------------------

/// Parse a chain `f a b c d` and return the depth of the resulting
/// left-leaning [`Expr::App`] tree.
pub fn medium_app_depth(input: &str) -> usize {
    todo!()
}

/// **Pratt vs recursive descent.** Show that the parser of [`crate`] is
/// `O(n)` on input of `n` infix operators, by counting the number of
/// `bump`s. Encode the count for `1 + 2 + 3 + ... + n` as the function
/// below.
pub fn medium_bump_count(n: usize) -> usize {
    todo!()
}

// ----- HARD -----------------------------------------------------------------

/// **Error recovery.** Modify the parser to recover at `;` and continue
/// (return a partial AST). Encode the trivial happy-path behaviour
/// here; the real implementation lives in your fork.
pub fn hard_recover_at_semicolon(input: &str) -> Vec<Expr> {
    todo!()
}

/// **GLR-style ambiguity detection.** Construct a string for which
/// *two* valid parses exist under our grammar (e.g. by overloading an
/// identifier as both a value and a type variable in a context the
/// grammar fails to disambiguate). Return the string.
pub fn hard_ambiguous_input() -> &'static str {
    todo!()
}
