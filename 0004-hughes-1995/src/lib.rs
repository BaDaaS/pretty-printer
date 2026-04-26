//! Course 0004 - Hughes 1995, *The design of a pretty-printing library*.
//!
//! Reference: John Hughes, *The design of a pretty-printing library*, in
//! *Advanced Functional Programming*, LNCS 925, 1995.
//!
//! Hughes introduced the *combinator* style. Compared to Oppen's stream of
//! tokens, Hughes' API is a tree: a `Doc` is built from primitives and
//! consumed by a renderer. This is also where the non-deterministic choice
//! operator `<|>` appears for the first time.

pub mod exercises;
pub mod solutions;

use std::rc::Rc;

// #anchor: hughes_doc
/// Hughes' `Doc` type. Compared to course 0002's `Doc` we add the *above*
/// constructor `$$` and the *choice* constructor `<|>`. We keep `Nest`
/// implicitly: a Hughes document is "above-aligned" by default; explicit
/// indentation comes from `Nest`.
#[derive(Clone)]
pub enum Doc {
    Empty,
    Text(String),
    /// `Above(a, b)` puts `a` above `b`, with `b` re-indented to the
    /// column where `a` started. This is `$$` in Hughes' paper.
    Above(Rc<Doc>, Rc<Doc>),
    /// `Beside(a, b)` puts `b` immediately after `a`. This is `<>`.
    Beside(Rc<Doc>, Rc<Doc>),
    Nest(usize, Rc<Doc>),
    /// Non-deterministic choice. Both arguments must produce *equivalent*
    /// flat layouts (for soundness): the renderer is allowed to pick
    /// either, choosing whichever fits.
    Choice(Rc<Doc>, Rc<Doc>),
}
// #end

// #anchor: hughes_combinators
/// Smart constructors mirroring the paper's notation.
pub fn empty() -> Doc {
    Doc::Empty
}
pub fn text<S: Into<String>>(s: S) -> Doc {
    Doc::Text(s.into())
}
pub fn beside(a: Doc, b: Doc) -> Doc {
    Doc::Beside(Rc::new(a), Rc::new(b))
}
pub fn above(a: Doc, b: Doc) -> Doc {
    Doc::Above(Rc::new(a), Rc::new(b))
}
pub fn nest(k: usize, d: Doc) -> Doc {
    Doc::Nest(k, Rc::new(d))
}
pub fn choice(a: Doc, b: Doc) -> Doc {
    Doc::Choice(Rc::new(a), Rc::new(b))
}

/// `sep xs = (xs[0] <> " " <> xs[1] <> ... ) <|> (xs[0] $$ xs[1] $$ ...)`.
/// The "fits-on-one-line-or-stack" combinator. This is the workhorse of
/// real Hughes-style pretty-printers.
pub fn sep(xs: Vec<Doc>) -> Doc {
    if xs.is_empty() {
        return empty();
    }
    let horizontal = xs
        .iter()
        .cloned()
        .reduce(|a, b| beside(beside(a, text(" ")), b))
        .unwrap();
    let vertical = xs.into_iter().reduce(above).unwrap();
    choice(horizontal, vertical)
}
// #end

// #anchor: hughes_render
/// Render a Hughes `Doc` into a string with a width budget. The naive
/// implementation explores both branches of every choice and is therefore
/// exponential in the number of choices. We use it to gain intuition; the
/// linear-time engineering arrives in courses 0005 and 0006.
pub fn render_naive(d: &Doc, width: usize) -> String {
    fn lines_of(d: &Doc, indent: usize, width: usize) -> Vec<String> {
        match d {
            Doc::Empty => vec![String::new()],
            Doc::Text(s) => vec![format!("{:1$}{2}", "", indent, s)],
            Doc::Beside(a, b) => {
                let la = lines_of(a, indent, width);
                if la.is_empty() {
                    return lines_of(b, indent, width);
                }
                let mut acc = la.clone();
                let last = acc.pop().unwrap();
                let new_indent = last.len();
                let lb = lines_of(b, new_indent, width);
                if lb.is_empty() {
                    acc.push(last);
                    return acc;
                }
                let mut iter = lb.into_iter();
                let first = iter.next().unwrap();
                acc.push(format!("{}{}", last, &first[new_indent.min(first.len())..]));
                acc.extend(iter);
                acc
            }
            Doc::Above(a, b) => {
                let mut la = lines_of(a, indent, width);
                la.extend(lines_of(b, indent, width));
                la
            }
            Doc::Nest(k, inner) => lines_of(inner, indent + k, width),
            Doc::Choice(a, b) => {
                let la = lines_of(a, indent, width);
                let max_a = la.iter().map(|s| s.len()).max().unwrap_or(0);
                if max_a <= width {
                    la
                } else {
                    lines_of(b, indent, width)
                }
            }
        }
    }
    lines_of(d, 0, width).join("\n")
}
// #end

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_renders_blank() {
        assert_eq!(render_naive(&empty(), 80), "");
    }

    #[test]
    fn beside_concatenates() {
        assert_eq!(render_naive(&beside(text("a"), text("b")), 80), "ab");
    }

    #[test]
    fn above_stacks() {
        assert_eq!(render_naive(&above(text("a"), text("b")), 80), "a\nb");
    }

    #[test]
    fn sep_horizontal_fits() {
        let d = sep(vec![text("a"), text("b"), text("c")]);
        assert_eq!(render_naive(&d, 80), "a b c");
    }

    #[test]
    fn sep_vertical_when_too_wide() {
        let d = sep(vec![text("aaaa"), text("bbbb"), text("cccc")]);
        assert_eq!(render_naive(&d, 5), "aaaa\nbbbb\ncccc");
    }
}
