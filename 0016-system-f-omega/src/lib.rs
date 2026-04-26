//! Course 0016 - Pretty-printer for System F omega.
//!
//! Theory references:
//! - Pierce, *Types and Programming Languages*, MIT Press, 2002,
//!   chapter 30 (System F omega).
//! - Frank Pfenning, *Lecture notes on F omega*, CMU 15-814.
//!   <http://www.cs.cmu.edu/~fp/courses/15814-f18/lectures/13-fomega.pdf>
//!
//! System F omega = System F + type-level computation. Kinds classify
//! types (like types classify values). The `*` kind is the "kind of all
//! types" and `* => *` is the "kind of type constructors taking one
//! type and producing one type" (e.g. `List`, `Option`).
//!
//! The parser of course
//! [0014](../../0014-parser/README.md) and the printer of
//! [0015](../../0015-system-f/README.md) already include the
//! constructs we need. This crate adds:
//!
//! - kind-aware printing of `forall A : K. T`,
//! - extra examples (`List`, `Functor`, `Monad`),
//! - tests showing F-omega-specific layouts.

pub mod exercises;
pub mod solutions;

pub use course_0015_system_f::{format, type_to_doc};

// #anchor: fomega_helpers
/// `format_with_kinds(input, width)`: for now, identical to
/// [`format`]; the printer of [`crate`]'s parent crate already handles
/// kinds. Kept here to give F-omega-specific examples a home.
pub fn format_with_kinds(input: &str, width: usize) -> Result<String, String> {
    course_0015_system_f::format(input, width)
}

/// Build a small "type constructor" sample: `forall F : * => *. F Int`.
pub fn higher_kinded_sample() -> &'static str {
    "\\f : forall F : * => *. F Int. f"
}
// #end

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn higher_kinded_kind_in_output() {
        let s = format_with_kinds(higher_kinded_sample(), 80).unwrap();
        assert!(s.contains("=>"), "expected => in {:?}", s);
    }

    #[test]
    fn nested_kinds() {
        let src = "\\\\F : (* => *) => *. F";
        let s = format_with_kinds(src, 80).unwrap();
        assert!(s.contains("(* => *)") || s.contains("(*=>*)"));
    }

    #[test]
    fn idempotent_higher_kinded() {
        let inputs = ["\\\\F : * => *. F", "\\f : forall F : * => *. F Int. f"];
        for input in inputs {
            let once = format_with_kinds(input, 80).unwrap();
            let twice = format_with_kinds(&once, 80).unwrap();
            assert_eq!(once, twice, "non-idempotent on {}", input);
        }
    }
}
