//! Course 0002 - The document model.
//!
//! Introduce the `Doc` IR. Two layouts (flat and broken) are encoded
//! together; the rendering pass picks one. Subsequent courses substitute
//! different rendering algorithms while keeping this IR.

pub mod exercises;
pub mod solutions;

use std::rc::Rc;

// #anchor: doc_definition
/// The pretty-printing intermediate representation.
///
/// We intentionally use `Rc<Doc>` for sub-documents so that the IR can be
/// shared (in real engines, sharing is critical for performance because the
/// same sub-document may be considered for rendering more than once).
#[derive(Clone)]
pub enum Doc {
    /// The empty document. The neutral element of [`concat`].
    Nil,
    /// Verbatim text. Must not contain newlines (a newline goes through
    /// [`Doc::Line`] so the renderer can manage indentation).
    Text(String),
    /// A line break. In *flat* mode it renders as `flat_alt` (default a
    /// single space). In *broken* mode it becomes a real newline followed
    /// by the current indent.
    Line { flat_alt: String },
    /// Concatenation of two documents.
    Concat(Rc<Doc>, Rc<Doc>),
    /// Increase the indent by `n` columns inside the inner document.
    Nest(usize, Rc<Doc>),
    /// A *choice*: try the inner document flat, fall back to broken.
    /// The flat layout is the default unless it would exceed the page
    /// width starting from the current column.
    Group(Rc<Doc>),
}
// #end

// #anchor: smart_constructors
/// Smart constructors. They look like the bare enum variants but return
/// `Doc` (not `Rc<Doc>`), so user code never deals with `Rc` directly.
pub fn nil() -> Doc {
    Doc::Nil
}

pub fn text<S: Into<String>>(s: S) -> Doc {
    Doc::Text(s.into())
}

/// A soft line break: a space when flat, a newline when broken.
pub fn line() -> Doc {
    Doc::Line {
        flat_alt: " ".to_string(),
    }
}

/// A line break that disappears entirely when flat.
pub fn line_or_empty() -> Doc {
    Doc::Line {
        flat_alt: String::new(),
    }
}

pub fn concat(a: Doc, b: Doc) -> Doc {
    Doc::Concat(Rc::new(a), Rc::new(b))
}

pub fn nest(indent: usize, d: Doc) -> Doc {
    Doc::Nest(indent, Rc::new(d))
}

pub fn group(d: Doc) -> Doc {
    Doc::Group(Rc::new(d))
}
// #end

// #anchor: render_simple
/// A naive renderer that always picks the *broken* layout. Used here only
/// to see what the IR looks like once linearised; a real renderer (course
/// 0005 onwards) decides flat vs broken per group.
pub fn render_broken(d: &Doc) -> String {
    fn go(d: &Doc, indent: usize, out: &mut String) {
        match d {
            Doc::Nil => {}
            Doc::Text(s) => out.push_str(s),
            Doc::Line { .. } => {
                out.push('\n');
                for _ in 0..indent {
                    out.push(' ');
                }
            }
            Doc::Concat(a, b) => {
                go(a, indent, out);
                go(b, indent, out);
            }
            Doc::Nest(n, inner) => go(inner, indent + n, out),
            Doc::Group(inner) => go(inner, indent, out),
        }
    }
    let mut out = String::new();
    go(d, 0, &mut out);
    out
}
// #end

// #anchor: render_flat
/// The "always flat" renderer. Each [`Doc::Line`] is emitted as its
/// `flat_alt`. This is the layout we pick for a group whose flat form fits.
pub fn render_flat(d: &Doc) -> String {
    fn go(d: &Doc, out: &mut String) {
        match d {
            Doc::Nil => {}
            Doc::Text(s) => out.push_str(s),
            Doc::Line { flat_alt } => out.push_str(flat_alt),
            Doc::Concat(a, b) => {
                go(a, out);
                go(b, out);
            }
            Doc::Nest(_, inner) => go(inner, out),
            Doc::Group(inner) => go(inner, out),
        }
    }
    let mut out = String::new();
    go(d, &mut out);
    out
}
// #end

// #anchor: example_let
/// `let x = e1 in e2`: the canonical example. We want
///
///   - flat:   `let x = e1 in e2`
///   - broken: `let x = e1\nin e2` with the body indented by 4.
pub fn let_in(name: &str, value: Doc, body: Doc) -> Doc {
    group(concat(
        nest(
            4,
            concat(text(format!("let {} = ", name)), concat(value, line())),
        ),
        concat(text("in "), body),
    ))
}
// #end

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_let_renders_inline() {
        let d = let_in("x", text("1"), text("x + 1"));
        assert_eq!(render_flat(&d), "let x = 1 in x + 1");
    }

    #[test]
    fn broken_let_indents_body() {
        let d = let_in("x", text("1"), text("x + 1"));
        let r = render_broken(&d);
        // First line ends after the value, second line is `in body`,
        // indented by four spaces from the `let`.
        assert!(r.contains("let x = 1"));
        assert!(r.contains("\n    in x + 1"));
    }

    #[test]
    fn nested_indent_accumulates() {
        let d = nest(2, nest(2, concat(line(), text("inner"))));
        assert_eq!(render_broken(&d), "\n    inner");
    }

    #[test]
    fn group_does_not_change_broken_renderer() {
        let d = group(concat(text("a"), concat(line(), text("b"))));
        assert_eq!(render_broken(&d), "a\nb");
    }
}
