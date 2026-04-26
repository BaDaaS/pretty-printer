//! Course 0006 - Lindig 2000, *Strictly pretty*.
//!
//! Reference: Christian Lindig, *Strictly pretty*, technical report,
//! Universitaet des Saarlandes, March 2000. PDF:
//! <https://lindig.github.io/papers/strictly-pretty-2000.pdf>
//!
//! Lindig re-derives Wadler's algorithm without lazy evaluation, suitable
//! for ML, OCaml, and Rust. The key engineering trick is to *interpret*
//! the document with an explicit work-list and to determine flat-vs-broken
//! at each `Group` by measuring the prefix in O(w) time.

pub mod exercises;
pub mod solutions;

use std::rc::Rc;

// #anchor: lindig_doc
/// Same algebra as Wadler. We reuse course
/// [0005](../../0005-wadler-1998/README.md)'s shape.
#[derive(Clone)]
pub enum Doc {
    Nil,
    Concat(Rc<Doc>, Rc<Doc>),
    Nest(usize, Rc<Doc>),
    Text(String),
    Line,
    Group(Rc<Doc>),
}
// #end

pub fn nil() -> Doc {
    Doc::Nil
}
pub fn text<S: Into<String>>(s: S) -> Doc {
    Doc::Text(s.into())
}
pub fn line() -> Doc {
    Doc::Line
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

// #anchor: lindig_mode
/// Once a group's mode is decided we treat its contents under that mode.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Flat,
    Break,
}
// #end

// #anchor: lindig_format
/// The renderer. The key data is a *work-list* of triples `(indent, mode,
/// doc)` that we process from the front.
///
/// At each `Group(d)` we tentatively try `Mode::Flat` and look ahead with
/// [`fits`]; if the flat prefix exceeds the remaining width we commit to
/// `Mode::Break`. Compared to Wadler's `best`, the only change is that we
/// never construct the candidate `SimpleDoc`; we only inspect the work-list
/// directly.
pub fn pretty(width: usize, d: Doc) -> String {
    let mut out = String::new();
    let mut col: usize = 0;
    let mut work: Vec<(usize, Mode, Rc<Doc>)> = vec![(0, Mode::Break, Rc::new(d))];
    while let Some((indent, mode, doc)) = work.pop() {
        match &*doc {
            Doc::Nil => {}
            Doc::Concat(a, b) => {
                work.push((indent, mode, b.clone()));
                work.push((indent, mode, a.clone()));
            }
            Doc::Nest(k, inner) => {
                work.push((indent + k, mode, inner.clone()));
            }
            Doc::Text(s) => {
                out.push_str(s);
                col += s.chars().count();
            }
            Doc::Line => match mode {
                Mode::Flat => {
                    out.push(' ');
                    col += 1;
                }
                Mode::Break => {
                    out.push('\n');
                    for _ in 0..indent {
                        out.push(' ');
                    }
                    col = indent;
                }
            },
            Doc::Group(inner) => {
                let trial = (indent, Mode::Flat, inner.clone());
                let remaining = width.saturating_sub(col) as i32;
                if fits(remaining, &trial, &work) {
                    work.push(trial);
                } else {
                    work.push((indent, Mode::Break, inner.clone()));
                }
            }
        }
    }
    out
}

/// Walk a hypothetical work-list (the trial entry plus the existing
/// suffix) and decide whether the next "line" fits in `w` columns. We
/// never allocate a `SimpleDoc`; instead we descend lazily through the
/// constructors.
fn fits(mut w: i32, trial: &(usize, Mode, Rc<Doc>), rest: &[(usize, Mode, Rc<Doc>)]) -> bool {
    let mut local: Vec<(usize, Mode, Rc<Doc>)> = Vec::with_capacity(8);
    local.push(trial.clone());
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
            Doc::Nest(k, inner) => {
                local.push((indent + k, mode, inner.clone()));
            }
            Doc::Text(s) => {
                w -= s.chars().count() as i32;
            }
            Doc::Line => match mode {
                Mode::Flat => {
                    w -= 1;
                }
                Mode::Break => {
                    return true;
                }
            },
            Doc::Group(inner) => {
                local.push((indent, Mode::Flat, inner.clone()));
            }
        }
    }
}
// #end

#[cfg(test)]
mod tests {
    use super::*;

    fn let_in(name: &str, value: Doc, body: Doc) -> Doc {
        group(concat(
            nest(
                4,
                concat(text(format!("let {} =", name)), concat(line(), value)),
            ),
            concat(line(), concat(text("in "), body)),
        ))
    }

    #[test]
    fn flat_fits() {
        let d = let_in("x", text("1"), text("x + 1"));
        assert_eq!(pretty(80, d), "let x = 1 in x + 1");
    }

    #[test]
    fn breaks_when_narrow() {
        let d = let_in("x", text("1"), text("x + 1"));
        assert!(pretty(5, d).contains('\n'));
    }

    #[test]
    fn nested_groups_indent() {
        let d = group(concat(
            text("outer:"),
            nest(
                2,
                concat(line(), group(concat(text("a"), concat(line(), text("b"))))),
            ),
        ));
        let _ = pretty(3, d);
    }
}
