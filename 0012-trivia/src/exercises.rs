//! Exercises for course 0012.

#![allow(dead_code, unused_variables, unused_imports, clippy::ptr_arg)]

use crate::{TokenT, Trivia};

// ----- EASY -----------------------------------------------------------------

/// Detach a comment from the leading trivia of a token. Returns the
/// comment text, or `None` if the token has no leading comment.
pub fn easy_detach_leading_comment<K>(t: &mut TokenT<K>) -> Option<String> {
    todo!()
}

// ----- MEDIUM ---------------------------------------------------------------

/// `attach_trailing(tokens)`: walk a sequence of tokens and move the
/// "first newline + everything after" of each token's trailing trivia
/// onto the *next* token's leading trivia. This is the canonical
/// algorithm for splitting trivia between tokens.
pub fn medium_attach_trailing<K: Clone>(tokens: Vec<TokenT<K>>) -> Vec<TokenT<K>> {
    todo!()
}

// ----- HARD -----------------------------------------------------------------

/// **Comment movement is hard.** Given a CST and a refactor that
/// rewrites `a + b` to `b + a`, decide where comments stay. Encode the
/// rule: comments attached to *operands* travel with their operand;
/// comments attached to the *operator* stay in place.
pub fn hard_swap_with_comments(s: &str) -> String {
    todo!()
}

/// **Property test.** Generate 100 random strings of nested parens and
/// verify [`crate::check_idempotent`] holds for the trivial formatter
/// `id`. Use `proptest` style as a comment but keep the function pure
/// for the unit tests.
pub fn hard_random_idempotence_corpus() -> Vec<String> {
    todo!()
}
