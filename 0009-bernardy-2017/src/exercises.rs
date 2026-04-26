//! Exercises for course 0009.

#![allow(dead_code, unused_variables, unused_imports, clippy::ptr_arg)]

use crate::{Doc, Layout};

// ----- EASY -----------------------------------------------------------------

/// State the asymptotic worst-case time complexity of [`crate::pretty`]
/// for a document of size `n` rendered at width `w`. Encode the answer
/// as a function `(n, w) -> n * w` (or whatever your derivation gives).
pub fn easy_complexity(n: usize, w: usize) -> usize {
    todo!()
}

// ----- MEDIUM ---------------------------------------------------------------

/// Implement a custom *cost function* over layouts and use it to pick a
/// best layout from a Pareto frontier. Bernardy's paper discusses
/// alternative cost functions (e.g. Euclidean). Pick yours and document
/// the trade-off.
pub fn medium_pick_best(set: &[Layout], cost: impl Fn(&Layout) -> usize) -> Option<&Layout> {
    todo!()
}

// ----- HARD -----------------------------------------------------------------

/// **Compare with greedy.** Given a [`Doc`], compute *both* Wadler's
/// greedy layout (course
/// [0005](../../0005-wadler-1998/README.md)) and Bernardy's optimal
/// layout, and return both heights. Use this on the
/// [`crate::Doc`]s in the test corpus to find documents on which the
/// greedy is worse.
pub fn hard_height_diff(d: &Doc, width: usize) -> (usize, usize) {
    todo!()
}

/// **Memoisation by AST identity.** Bernardy's algorithm is `O(n * w)`
/// only if frontier(d, ...) is computed once per *node*. Add memoisation
/// keyed on `Rc::as_ptr(d)` to ensure this. Without it, the algorithm
/// can be exponential on shared sub-documents.
pub fn hard_memoised_pretty(width: usize, d: Doc) -> String {
    todo!()
}
