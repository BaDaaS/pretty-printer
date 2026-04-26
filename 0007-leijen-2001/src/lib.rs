//! Course 0007 - Leijen 2001, `wl-pprint`.
//!
//! Reference: Daan Leijen, *PPrint, a prettier printer*, Department of
//! Computer Science, Universiteit Utrecht, 2001.
//! <https://hackage.haskell.org/package/wl-pprint>
//! <https://hackage.haskell.org/package/prettyprinter>
//!
//! Leijen's library is the Wadler/Lindig core
//! (course [0005](../../0005-wadler-1998/README.md),
//! [0006](../../0006-lindig-2000/README.md)) plus a large suite of derived
//! combinators that capture common formatting patterns: alignment,
//! hanging indents, soft and hard newlines, and `fill`-style operators.
//!
//! We extend the IR with the ones that are *primitive* for these
//! combinators (`Align`, `HardLine`) and derive the rest.

pub mod exercises;
pub mod solutions;

use std::rc::Rc;

// #anchor: leijen_doc
/// `Doc` extended with two extra constructors that only Leijen-style
/// combinators need.
#[derive(Clone)]
pub enum Doc {
    Nil,
    Concat(Rc<Doc>, Rc<Doc>),
    Nest(usize, Rc<Doc>),
    Text(String),
    Line {
        flat_alt: String,
    },
    /// A line that always breaks regardless of the surrounding mode.
    HardLine,
    Group(Rc<Doc>),
    /// Render the inner document with the indent set to the *current*
    /// column rather than the surrounding nest. This is the heart of
    /// `align`.
    Align(Rc<Doc>),
}
// #end

// #anchor: leijen_combinators
pub fn nil() -> Doc {
    Doc::Nil
}
pub fn text<S: Into<String>>(s: S) -> Doc {
    Doc::Text(s.into())
}
pub fn line() -> Doc {
    Doc::Line {
        flat_alt: " ".into(),
    }
}
pub fn linebreak() -> Doc {
    Doc::Line {
        flat_alt: "".into(),
    }
}
pub fn hardline() -> Doc {
    Doc::HardLine
}
pub fn concat(a: Doc, b: Doc) -> Doc {
    Doc::Concat(Rc::new(a), Rc::new(b))
}
pub fn nest(k: usize, d: Doc) -> Doc {
    Doc::Nest(k, Rc::new(d))
}
pub fn group(d: Doc) -> Doc {
    Doc::Group(Rc::new(d))
}
pub fn align(d: Doc) -> Doc {
    Doc::Align(Rc::new(d))
}

/// `softline = group(line)`. A space when flat, a newline when broken.
pub fn softline() -> Doc {
    group(line())
}

/// `softbreak = group(linebreak)`. Empty when flat, newline when broken.
pub fn softbreak() -> Doc {
    group(linebreak())
}

/// `hsep(xs)`: separate by spaces, no choice.
pub fn hsep(xs: Vec<Doc>) -> Doc {
    join(text(" "), xs)
}

/// `vsep(xs)`: separate by [`line`] inside a [`group`], so it is either
/// space-separated or line-separated.
pub fn vsep(xs: Vec<Doc>) -> Doc {
    group(join(line(), xs))
}

/// `fillSep(xs)`: greedily pack as many `xs` as possible per line.
pub fn fill_sep(xs: Vec<Doc>) -> Doc {
    join(softline(), xs)
}

/// `enclose_sep(left, right, sep, xs)`: bracket xs with `left`/`right`
/// and separate by `sep` (each element optionally on its own line).
pub fn enclose_sep(left: Doc, right: Doc, sep: Doc, xs: Vec<Doc>) -> Doc {
    if xs.is_empty() {
        return concat(left, right);
    }
    let mut iter = xs.into_iter();
    let mut acc = iter.next().unwrap();
    for x in iter {
        acc = concat(acc, concat(sep.clone(), x));
    }
    group(concat(
        left,
        concat(
            nest(2, concat(softbreak(), acc)),
            concat(softbreak(), right),
        ),
    ))
}

/// `hang(k, d)`: indent `d` by `k` and render with the indent re-aligned
/// to the current column.
pub fn hang(k: usize, d: Doc) -> Doc {
    align(nest(k, d))
}

/// `indent(k, d)`: prepend `k` spaces to `d`'s first line and indent
/// the rest by `k`.
pub fn indent(k: usize, d: Doc) -> Doc {
    let prefix = text(" ".repeat(k));
    hang(k, concat(prefix, d))
}

fn join(sep: Doc, xs: Vec<Doc>) -> Doc {
    let mut iter = xs.into_iter();
    let Some(first) = iter.next() else {
        return nil();
    };
    let mut acc = first;
    for x in iter {
        acc = concat(acc, concat(sep.clone(), x));
    }
    acc
}
// #end

// #anchor: leijen_render
/// Renderer for the extended IR. We track the current *column* and use it
/// for `Align`. The fits/mode logic is the same as in course
/// [0006](../../0006-lindig-2000/README.md).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Flat,
    Break,
}

pub fn pretty(width: usize, d: Doc) -> String {
    let mut out = String::new();
    let mut col: usize = 0;
    // (indent, mode, doc).
    let mut work: Vec<(usize, Mode, Rc<Doc>)> = vec![(0, Mode::Break, Rc::new(d))];
    while let Some((indent, mode, doc)) = work.pop() {
        match &*doc {
            Doc::Nil => {}
            Doc::Concat(a, b) => {
                work.push((indent, mode, b.clone()));
                work.push((indent, mode, a.clone()));
            }
            Doc::Nest(k, inner) => work.push((indent + k, mode, inner.clone())),
            Doc::Text(s) => {
                out.push_str(s);
                col += s.chars().count();
            }
            Doc::Line { flat_alt } => match mode {
                Mode::Flat => {
                    out.push_str(flat_alt);
                    col += flat_alt.chars().count();
                }
                Mode::Break => {
                    out.push('\n');
                    for _ in 0..indent {
                        out.push(' ');
                    }
                    col = indent;
                }
            },
            Doc::HardLine => {
                out.push('\n');
                for _ in 0..indent {
                    out.push(' ');
                }
                col = indent;
            }
            Doc::Group(inner) => {
                let trial = (indent, Mode::Flat, inner.clone());
                let remaining = width.saturating_sub(col) as i32;
                if fits(remaining, &trial, &work) {
                    work.push(trial);
                } else {
                    work.push((indent, Mode::Break, inner.clone()));
                }
            }
            Doc::Align(inner) => {
                work.push((col, mode, inner.clone()));
            }
        }
    }
    out
}

fn fits(mut w: i32, trial: &(usize, Mode, Rc<Doc>), rest: &[(usize, Mode, Rc<Doc>)]) -> bool {
    let mut local: Vec<(usize, Mode, Rc<Doc>)> = vec![trial.clone()];
    let mut tail = rest.iter().rev().cloned().collect::<Vec<_>>();
    loop {
        if w < 0 {
            return false;
        }
        let next = local.pop().or_else(|| tail.pop());
        let Some((indent, mode, doc)) = next else {
            return true;
        };
        match &*doc {
            Doc::Nil => {}
            Doc::Concat(a, b) => {
                local.push((indent, mode, b.clone()));
                local.push((indent, mode, a.clone()));
            }
            Doc::Nest(k, inner) => local.push((indent + k, mode, inner.clone())),
            Doc::Text(s) => w -= s.chars().count() as i32,
            Doc::Line { flat_alt } => match mode {
                Mode::Flat => w -= flat_alt.chars().count() as i32,
                Mode::Break => return true,
            },
            Doc::HardLine => return true,
            Doc::Group(inner) => local.push((indent, Mode::Flat, inner.clone())),
            Doc::Align(inner) => local.push((indent, mode, inner.clone())),
        }
    }
}
// #end

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hsep_basic() {
        let d = hsep(vec![text("a"), text("b"), text("c")]);
        assert_eq!(pretty(80, d), "a b c");
    }

    #[test]
    fn vsep_breaks_when_narrow() {
        let d = vsep(vec![text("aaaa"), text("bbbb"), text("cccc")]);
        assert!(pretty(5, d).contains('\n'));
    }

    #[test]
    fn enclose_sep_brackets() {
        let d = enclose_sep(text("("), text(")"), text(", "), vec![text("a"), text("b")]);
        assert_eq!(pretty(80, d), "(a, b)");
    }

    #[test]
    fn align_indents_to_column() {
        let d = concat(
            text("xx"),
            align(concat(text("a"), concat(hardline(), text("b")))),
        );
        // After "xx" the column is 2; align sets indent=2, so "b" appears
        // two spaces from the left.
        assert_eq!(pretty(80, d), "xxa\n  b");
    }

    #[test]
    fn hardline_always_breaks() {
        let d = concat(text("a"), concat(hardline(), text("b")));
        assert_eq!(pretty(80, d), "a\nb");
    }
}
