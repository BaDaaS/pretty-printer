//! Exercises for course 0016.

#![allow(dead_code, unused_variables, unused_imports, clippy::ptr_arg)]

// ----- EASY -----------------------------------------------------------------

/// Print the kind `(* => *) => * => *` and return the resulting string.
/// (You may build a `Kind` and call `kind_to_doc` from
/// [`course_0015_system_f`], or build a small expression that contains
/// it as an annotation.)
pub fn easy_kind_string() -> String {
    todo!()
}

// ----- MEDIUM ---------------------------------------------------------------

/// **Functor type.** Given the type
/// `forall F : * => *. (forall A B. (A -> B) -> F A -> F B) -> F`,
/// pretty-print it at width 30. State (in a comment) where the breaks
/// land.
pub fn medium_functor_type(width: usize) -> String {
    todo!()
}

// ----- HARD -----------------------------------------------------------------

/// **State monad.** Pretty-print a fragment of the State monad in F
/// omega: `forall S A. S -> (A, S)`. (The pair type is encoded
/// church-style; you may approximate it as a single `Pair` type
/// constructor of kind `* => * => *`.)
pub fn hard_state_monad_signature(width: usize) -> String {
    todo!()
}
