//! Exercises for course 0008.

#![allow(dead_code, unused_variables, unused_imports, clippy::ptr_arg)]

use crate::Tok;

// ----- EASY -----------------------------------------------------------------

/// Compute the maximum width that the buffer of [`crate::StreamPrinter`]
/// will ever hold for the input `[Open, t1, Soft, t2, Soft, t3, Close]`.
/// Express it as a function of `width`.
pub fn easy_buffer_bound(width: i32) -> i32 {
    todo!()
}

// ----- MEDIUM ---------------------------------------------------------------

/// Implement a *consistent vs inconsistent* variant of `try_break_first_group`:
/// for an inconsistent group, only break the *first* `Soft` whose flat
/// width tipped the buffer over the budget, not all of them. Show by
/// example which group flavour is asymptotically smaller for a list of n
/// numbers in width w.
pub fn medium_break_inconsistent(queue: &mut Vec<Tok>) -> bool {
    todo!()
}

// ----- HARD -----------------------------------------------------------------

/// **Theory.** Prove the Chitil/Swierstra invariant: at any point during
/// streaming, `queued_width <= width`. Encode the proof obligation as a
/// runtime assertion in [`crate::StreamPrinter::push`] (you may copy the
/// source) and run it on a corpus of randomly generated token streams.
pub fn hard_invariant_check(width: i32, stream: Vec<Tok>) -> Result<(), String> {
    todo!()
}

/// **Optimisation.** Replace the `VecDeque<Tok>` with a `VecDeque<u32>` of
/// indices into a flat token arena, eliminating per-token `String`
/// allocations. Benchmark on a 10000-token stream.
pub fn hard_arena_streaming(width: i32, stream: &[Tok]) -> String {
    todo!()
}
