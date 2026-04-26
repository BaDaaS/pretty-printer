//! Exercises for course 0017.

#![allow(dead_code, unused_variables, unused_imports, clippy::ptr_arg)]

use crate::{MacroDef, Program};

// ----- EASY -----------------------------------------------------------------

/// Build a `MacroDef` for `swap(p) = (snd p, fst p)`. Return its
/// pretty-printed form at width 80.
pub fn easy_swap_macro() -> String {
    todo!()
}

// ----- MEDIUM ---------------------------------------------------------------

/// **Hygiene preview.** Two macros that use the same internal variable
/// name `tmp` should not collide when one is invoked inside the other.
/// Encode the rule: rename the inner `tmp` to `tmp1` before printing.
/// Return the renamed body.
pub fn medium_alpha_rename(body: &str, from: &str, to: &str) -> String {
    todo!()
}

// ----- HARD -----------------------------------------------------------------

/// **Macro expansion.** Given a [`Program`] and an entry expression
/// that calls a macro, expand the macro substituting parameters by
/// arguments, and return the post-expansion source.
pub fn hard_expand(p: &Program, call: &str) -> String {
    todo!()
}
