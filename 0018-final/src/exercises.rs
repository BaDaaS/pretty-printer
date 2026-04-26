//! Exercises for course 0018.

#![allow(dead_code, unused_variables, unused_imports, clippy::ptr_arg)]

// ----- EASY -----------------------------------------------------------------

/// Run [`crate::format_program`] on `\x. x` and return whether the
/// result is `\x. x`.
pub fn easy_id_is_id() -> bool {
    todo!()
}

// ----- MEDIUM ---------------------------------------------------------------

/// Generate a corpus of 100 random System F terms (using a simple PRNG)
/// and verify both [`crate::idempotent`] and [`crate::parse_roundtrip`]
/// hold for them. Return `(idempotent_ok, roundtrip_ok)`.
pub fn medium_property_test(width: usize) -> (bool, bool) {
    todo!()
}

// ----- HARD -----------------------------------------------------------------

/// **Stack-overflow probe.** Construct a 100k-deep `App(App(... f, x), x)`
/// and confirm the formatter does not stack-overflow at width 80. Return
/// the length of the resulting formatted string.
pub fn hard_deep_app(n: usize, width: usize) -> usize {
    todo!()
}

/// **Add macro support.** Modify [`crate::format_program`] to accept
/// `macro name(p1, ...) = body` definitions before the entry expression
/// and return them as part of the output. Test that idempotence and
/// roundtrip continue to hold.
pub fn hard_macro_program_format(input: &str, width: usize) -> Result<String, String> {
    todo!()
}
