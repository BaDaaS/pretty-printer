//! Reference solutions for course 0016.

#[allow(unused_imports)]
use course_0014_parser::{parse, Kind};

pub fn easy_kind_string() -> String {
    // Build a small annotation: `\\F : (* => *) => * => *. F` and
    // extract the kind text from the formatted output.

    crate::format_with_kinds("\\\\F : (* => *) => * => *. F", 80).unwrap_or_default()
}

pub fn medium_functor_type(width: usize) -> String {
    // Our grammar's forall takes one variable at a time; chain them.
    let src = "\\f : forall F : * => *. forall A. forall B. (A -> B) -> F A -> F B. f";
    crate::format_with_kinds(src, width).unwrap_or_default()
}

pub fn hard_state_monad_signature(width: usize) -> String {
    let src = "\\f : forall S. forall A. S -> Pair A S. f";
    crate::format_with_kinds(src, width).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easy_renders_kind() {
        let s = easy_kind_string();
        assert!(s.contains("=>"));
    }

    #[test]
    fn medium_renders_functor() {
        let s = medium_functor_type(30);
        assert!(s.contains("forall"));
    }

    #[test]
    fn hard_renders_state() {
        let s = hard_state_monad_signature(30);
        assert!(s.contains("forall"));
    }
}
