//! Course 0000 - Introduction.
//!
//! Runnable examples from the course README. Anchors mark the slices that
//! the README's `fromFile:` blocks pull from.

pub mod exercises;
pub mod solutions;

// #anchor: hello_pretty_printing
/// The simplest possible pretty-printer: print a string as-is.
/// We will replace this with progressively richer versions in every
/// subsequent course.
pub fn hello_pretty_printing() -> String {
    String::from("hello, pretty-printing")
}
// #end

// #anchor: pretty_printer_signature
/// A pretty-printer is a function `T -> String` where `T` is some
/// abstract syntactic structure (an AST, a `Doc`, a token stream, etc.)
/// and the resulting string is required to satisfy at least:
///
///   1. Soundness: parsing the string back yields a tree alpha-equivalent
///      to the input.
///   2. Idempotence: pretty-printing a pretty-printed string is a no-op
///      modulo whitespace.
///   3. Width-respecting: no line exceeds the requested width unless a
///      single token is longer than the width.
pub trait PrettyPrinter<T> {
    fn pretty(&self, tree: &T, width: usize) -> String;
}
// #end

// #anchor: pretty_complexity
/// A useful taxonomy of algorithms by asymptotic cost. `n` is the size of
/// the input document; `w` is the requested width.
///
/// | Algorithm                    | Time           | Space    |
/// | ---------------------------- | -------------- | -------- |
/// | Naive concat (course 0001)   | O(n)           | O(n)     |
/// | Oppen 1980 (course 0003)     | O(n)           | O(w)     |
/// | Wadler 1998 (course 0005)    | O(n) lazy      | O(n)     |
/// | Lindig 2000 (course 0006)    | O(n)           | O(n)     |
/// | Chitil/Swierstra 2005-2009   | O(n)           | O(w)     |
/// | Bernardy 2017 (course 0009)  | O(n * w)       | O(n * w) |
pub fn complexity_table_size() -> usize {
    6
}
// #end

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hello() {
        assert_eq!(hello_pretty_printing(), "hello, pretty-printing");
    }

    #[test]
    fn taxonomy_has_six_rows() {
        assert_eq!(complexity_table_size(), 6);
    }
}
