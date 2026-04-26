//! Exercises for course 0007.

#![allow(dead_code, unused_variables, unused_imports, clippy::ptr_arg)]

use crate::Doc;

// ----- EASY -----------------------------------------------------------------

/// `parens(d)`: wrap `d` in `(` and `)`. State the number of allocations.
pub fn easy_parens(d: Doc) -> Doc {
    todo!()
}

/// `brackets(d)`: wrap `d` in `[` and `]`.
pub fn easy_brackets(d: Doc) -> Doc {
    todo!()
}

// ----- MEDIUM (interview / take-home) --------------------------------------

/// `cat(xs)`: like [`crate::vsep`] but with no separator. Either join with
/// nothing or stack vertically.
pub fn medium_cat(xs: Vec<Doc>) -> Doc {
    todo!()
}

/// JSON pretty-printer. Given a [`serde_json::Value`]-style ADT (defined
/// below), produce a `Doc` whose flat layout is the canonical compact
/// JSON and whose broken layout indents by 2.
pub enum Json {
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

pub fn medium_json(j: &Json) -> Doc {
    todo!()
}

// ----- HARD (principal / staff) -------------------------------------------

/// **Stack analysis.** [`crate::pretty`] uses an explicit work-list
/// `Vec<...>` to avoid recursion. State the maximum work-list depth as a
/// function of the document. Encode your answer in this function.
pub fn hard_max_worklist_depth(d: &Doc) -> usize {
    todo!()
}

/// **Optimisation.** Implement a `pretty_into(width, d, &mut String)`
/// variant that re-uses an existing `String` buffer instead of allocating.
/// Measure the difference on a 10000-element list. (No assertion is
/// enforced; demonstrate the change in your benchmark.)
pub fn hard_pretty_into(width: usize, d: Doc, buf: &mut String) {
    todo!()
}

/// **LeetCode-style.** *N-ary tree of strings, render Lisp-style.*
///
/// Given a tree where each node has a label and children, produce a
/// [`Doc`] that renders either as `(label child1 child2 ...)` (when it
/// fits) or as
///
/// ```text
/// (label
///   child1
///   child2
///   ...)
/// ```
///
/// Use [`crate::group`] and [`crate::nest`].
pub struct Tree {
    pub label: String,
    pub children: Vec<Tree>,
}
pub fn hard_lisp_tree(t: &Tree) -> Doc {
    todo!()
}
