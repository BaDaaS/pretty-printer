//! Exercises for course 0015.

#![allow(dead_code, unused_variables, unused_imports, clippy::ptr_arg)]

use course_0014_parser::Expr;

// ----- EASY -----------------------------------------------------------------

/// Use [`crate::format`] to print `\x. \y. \z. x y z` at width 8 and
/// return the number of newlines in the output.
pub fn easy_curry_newlines() -> usize {
    todo!()
}

// ----- MEDIUM ---------------------------------------------------------------

/// **Roundtrip property.** Given a corpus of well-formed inputs, format
/// each, parse the result, format again, parse again, compare ASTs.
/// Return `Ok(())` if every roundtrip preserves the AST.
pub fn medium_roundtrip(corpus: &[&str], width: usize) -> Result<(), String> {
    todo!()
}

// ----- HARD -----------------------------------------------------------------

/// **Church encoding.** Pretty-print Church-encoded booleans:
///
///   `true  = \\A. \t : A. \f : A. t`
///   `false = \\A. \t : A. \f : A. f`
///   `not = \b : forall A. A -> A -> A. \\A. \t : A. \f : A. b [A] f t`
///
/// Return the formatted string of the `not` definition at width 40.
pub fn hard_church_not(width: usize) -> String {
    todo!()
}

/// **Compare with Wadler.** Wadler's formatter would render
/// `let x = e1 in e2` differently from ours when `e2` itself contains
/// a `let`. Construct an example and compare. Encode the input and the
/// formatter output as the return value.
pub fn hard_let_in_let_example(width: usize) -> (String, String) {
    todo!()
}
