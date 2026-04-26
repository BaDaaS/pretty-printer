//! Exercises for course 0000.
//!
//! Replace each `todo!()` with a real implementation, then run
//! `cargo test -p course_0000_introduction --tests` to check.

#![allow(dead_code, unused_variables)]

// ----- EASY -----------------------------------------------------------------

/// Return the canonical name of the central data structure of the rest of
/// the course (hint: it appears in every paper from Hughes 1995 onwards).
pub fn easy_central_data_structure_name() -> &'static str {
    todo!("return the three-letter name")
}

// ----- MEDIUM ---------------------------------------------------------------

/// Given a string with `\n` newlines, return the length of the longest line
/// (excluding the terminator). This is the kind of measurement that every
/// later renderer needs.
pub fn medium_max_line_width(s: &str) -> usize {
    todo!("split on newlines and take the max length")
}

// ----- HARD -----------------------------------------------------------------

/// A pretty-printer is *idempotent* if applying it twice gives the same
/// output as applying it once. Decide whether `f` is idempotent on the
/// supplied corpus, and return either `Ok(())` or `Err(counterexample)`.
///
/// This is the workhorse property test we will reuse for the System F
/// printer in course 0018.
pub fn hard_check_idempotent<F>(f: F, corpus: &[&str]) -> Result<(), String>
where
    F: Fn(&str) -> String,
{
    todo!("apply f twice and compare")
}
