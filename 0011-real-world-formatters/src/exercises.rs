//! Exercises for course 0011.

#![allow(dead_code, unused_variables, unused_imports, clippy::ptr_arg)]

use crate::{Diagnostic, LinterReport, Severity};

// ----- EASY -----------------------------------------------------------------

/// For each formatter listed, return which engine family it belongs to:
/// `"oppen"`, `"wadler"`, `"bernardy"`, or `"hybrid"`. Use the README of
/// course 0011 as your source.
pub fn easy_engine_family(formatter: &str) -> &'static str {
    todo!()
}

// ----- MEDIUM ---------------------------------------------------------------

/// Many real formatters carry a *config* with knobs. Define your own
/// `Config` struct with fields `width: usize`, `tab_size: usize`,
/// `use_tabs: bool`, `trailing_comma: TrailingComma`. Implement
/// `Default` matching `prettier`'s defaults (80, 2, false, "es5"). See
/// [`crate::solutions::Config`] for a reference solution.
pub fn medium_describe_default_config() -> (usize, usize, bool) {
    todo!()
}

// ----- HARD -----------------------------------------------------------------

/// **Comparative analysis.** Pick a real formatter (e.g. `dprint-core`),
/// read its source, and write a one-paragraph summary of how it differs
/// from this course's [`crate`] implementation. Encode the answer as the
/// name of the formatter and a single sentence.
pub fn hard_dprint_core_summary() -> (&'static str, &'static str) {
    todo!()
}
