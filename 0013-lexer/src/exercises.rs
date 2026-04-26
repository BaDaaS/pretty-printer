//! Exercises for course 0013.

#![allow(dead_code, unused_variables, unused_imports, clippy::ptr_arg)]

use crate::{Token, TokenKind, Trivia};

// ----- EASY -----------------------------------------------------------------

/// Compute the *line* and *column* of byte offset `pos` in `source`.
/// Both are 1-indexed.
pub fn easy_line_col(source: &str, pos: usize) -> (usize, usize) {
    todo!()
}

// ----- MEDIUM ---------------------------------------------------------------

/// Add a *float* literal token to the lexer. Modify [`crate::lex_one`]
/// (in your local fork) to accept `1.5`, `0.0`, `2.5e3`. Return the
/// regular expression that describes the float syntax (purely as a
/// string for documentation).
pub fn medium_float_regex() -> &'static str {
    todo!()
}

// ----- HARD -----------------------------------------------------------------

/// **Maximal munch.** Most lexers use the *longest match* rule: at each
/// position, take the longest token that matches. Prove that the lexer
/// in [`crate`] uses maximal munch by exhibiting an input where a
/// non-maximal lexer would produce a different token sequence. Encode
/// the input as the return value.
pub fn hard_maximal_munch_input() -> &'static str {
    todo!()
}

/// **NFA -> DFA conversion.** Given the regex `(a|b)*abb` (Thompson's
/// canonical example), construct the NFA, then the DFA, then the
/// minimal DFA. Return the number of states of the minimal DFA.
pub fn hard_minimal_dfa_states_for_aabb() -> usize {
    todo!()
}
