//! Exercises for course 0002.

#![allow(dead_code, unused_variables)]

use crate::Doc;

// ----- EASY -----------------------------------------------------------------

/// Build a `Doc` for `f(x, y, z)` whose flat form is `f(x, y, z)` and whose
/// broken form is
///
/// ```text
/// f(
///     x,
///     y,
///     z,
/// )
/// ```
pub fn easy_call_three() -> Doc {
    todo!()
}

// ----- MEDIUM ---------------------------------------------------------------

/// Generic n-ary `cat` (repeated concat). Convention: an empty slice gives
/// [`Doc::Nil`].
pub fn medium_cat(parts: &[Doc]) -> Doc {
    todo!()
}

/// Insert a separator between consecutive elements:
/// `intersperse(sep, xs) = xs[0] sep xs[1] sep ... sep xs[n-1]`.
pub fn medium_intersperse(sep: Doc, xs: &[Doc]) -> Doc {
    todo!()
}

// ----- HARD -----------------------------------------------------------------

/// Compute the *width* of the flat layout of `d` without rendering it. This
/// is the basic measurement function every renderer needs. Recurse over the
/// IR; you must handle [`Doc::Group`] and [`Doc::Nest`] correctly. Lines
/// always count as their `flat_alt` width.
pub fn hard_flat_width(d: &Doc) -> usize {
    todo!()
}
