//! Exercises for course 0006.
//!
//! Exam-/interview-style. The hard ones are open-ended: write the answer,
//! ideally with an asymptotic argument, and verify the unit tests pass.

#![allow(dead_code, unused_variables, unused_imports)]

use crate::Doc;

// ----- EASY (~ junior interview) -------------------------------------------

/// Implement `space()`: a single literal space.
pub fn easy_space() -> Doc {
    todo!()
}

/// Given `parts`, return the document `parts[0] line parts[1] line ...
/// parts[n-1]` wrapped in a single `group`. State the time complexity of
/// your construction.
pub fn easy_join_with_line(parts: Vec<Doc>) -> Doc {
    todo!()
}

// ----- MEDIUM (~ senior interview) -----------------------------------------

/// Suppose you receive a stream of N tokens to format and you may pick
/// either the Oppen renderer (course
/// [0003](../../0003-oppen-1980/README.md)) or Lindig's. Each token is
/// `O(1)` bytes. Justify in code which renderer you should use if:
///
///  - you are formatting a 2-GB Lean term on a CI runner with 256 MB of RAM,
///  - you are formatting a small Wadler `Doc` produced from a 200-line file.
///
/// Encode the answer as `RendererChoice::Oppen` or `RendererChoice::Lindig`
/// for each scenario.
pub enum RendererChoice {
    Oppen,
    Lindig,
}

pub fn medium_renderer_choice_2gb_term() -> RendererChoice {
    todo!()
}

pub fn medium_renderer_choice_small_doc() -> RendererChoice {
    todo!()
}

/// Implement `flatten_eq(a, b) -> bool`: returns true iff `flatten(a) ==
/// flatten(b)` (where `flatten` collapses `Line` to a space and discards
/// the right operand of `Group`). This is the soundness invariant for
/// every `Group` in our IR; in CI you would run it as a property test.
pub fn medium_flatten_eq(a: &Doc, b: &Doc) -> bool {
    todo!()
}

// ----- HARD (~ principal / staff interview, take-home) ---------------------

/// Memoised `fits`. The greedy renderer of [`crate::pretty`] never visits
/// the same `Doc` node twice in `fits`, but a contrived adversarial input
/// could revisit the same sub-document (via `Rc` sharing) many times. Add
/// memoisation by identity (`Rc::as_ptr`) so that an adversarial document
/// of size `n` with sharing of width `w` still costs `O(n + w)` total.
///
/// Prove a tight bound on the worst-case time.
pub fn hard_pretty_memoised(width: usize, d: Doc) -> String {
    todo!()
}

/// LeetCode-style: *Group bracket sequences*.
///
/// Given a string `s` of `(` and `)`, group balanced sub-expressions and
/// pretty-print so that each unbalanced break expands. Return the
/// pretty-printed string at the given width. Example:
///
/// ```text
/// input:  "(((a)b)(c(d)))"
/// width:  4
/// output:
/// (
///   (
///     (a)b
///   )
///   (c(d))
/// )
/// ```
///
/// Hint: build a `Doc` from the parse tree, then call [`crate::pretty`].
pub fn hard_group_brackets(s: &str, width: usize) -> String {
    todo!()
}

/// Open-ended: explain why Lindig's `fits` cannot be naively memoised on a
/// single (indent, mode) key in O(n). Write the answer as a doc-comment
/// and verify the property in [`hard_explain_fits_subtlety_assertion`].
///
/// (No code is required for the explanation; the test below sketches the
/// adversary by counting calls.)
pub fn hard_explain_fits_subtlety_assertion(call_count: usize) -> bool {
    // Pass when call_count is bounded by a small constant times the doc
    // size for the worst case in the README. Tune the bound after you
    // have justified the answer.
    todo!()
}
