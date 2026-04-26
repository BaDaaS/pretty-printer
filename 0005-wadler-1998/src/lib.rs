//! Course 0005 - Wadler 1998, *A prettier printer*.
//!
//! Reference: Philip Wadler, *A prettier printer*, in *The Fun of
//! Programming*, Palgrave Macmillan, 2003. PDF:
//! <https://homepages.inf.ed.ac.uk/wadler/papers/prettier/prettier.pdf>
//!
//! Wadler distilled Hughes' API down to a small set of primitives, gave a
//! complete equational specification, and showed a one-page implementation
//! that satisfies the spec. The algorithm is *greedy*: at each `Group` it
//! picks the flat layout if it fits the remaining width.
//!
//! Our renderer is a strict transliteration of the Haskell `best`
//! function, with thunks replaced by an explicit work-list (the
//! `SimpleDoc` representation).

pub mod exercises;
pub mod solutions;

use std::rc::Rc;

// #anchor: wadler_doc
/// Wadler's `Doc`: only six constructors. `Union(a, b)` is the choice
/// operator and is always introduced via [`group`], which guarantees the
/// invariant that `flatten(a) == b` (or rather that `a` is `flatten(b)`).
#[derive(Clone)]
pub enum Doc {
    Nil,
    Concat(Rc<Doc>, Rc<Doc>),
    Nest(usize, Rc<Doc>),
    Text(String),
    Line,
    Union(Rc<Doc>, Rc<Doc>),
}
// #end

// #anchor: wadler_combinators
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

/// Replace every `Line` with a single space, removing the choice. This is
/// Wadler's `flatten` and is invoked under [`group`].
pub fn flatten(d: &Doc) -> Doc {
    match d {
        Doc::Nil => Doc::Nil,
        Doc::Concat(a, b) => concat(flatten(a), flatten(b)),
        Doc::Nest(k, inner) => nest(*k, flatten(inner)),
        Doc::Text(s) => Doc::Text(s.clone()),
        Doc::Line => Doc::Text(" ".to_string()),
        Doc::Union(a, _) => flatten(a),
    }
}

/// `group(d) = flatten(d) <|> d`. Either lay `d` out flat or use it as is.
pub fn group(d: Doc) -> Doc {
    Doc::Union(Rc::new(flatten(&d)), Rc::new(d))
}
// #end

// #anchor: simple_doc
/// `SimpleDoc` is a *normalised* document: a flat sequence of texts and
/// hard newlines. Wadler's renderer produces this and a final pass walks
/// it to emit characters. We collapse the two passes into one for clarity.
#[derive(Debug, Clone)]
pub enum SimpleDoc {
    Empty,
    SText(String, Rc<SimpleDoc>),
    SLine(usize, Rc<SimpleDoc>),
}

/// Concatenate a `SimpleDoc` to text output.
pub fn render_simple(s: &SimpleDoc, out: &mut String) {
    match s {
        SimpleDoc::Empty => {}
        SimpleDoc::SText(t, rest) => {
            out.push_str(t);
            render_simple(rest, out);
        }
        SimpleDoc::SLine(k, rest) => {
            out.push('\n');
            for _ in 0..*k {
                out.push(' ');
            }
            render_simple(rest, out);
        }
    }
}
// #end

// #anchor: wadler_best
/// `best` walks the document and produces a [`SimpleDoc`]. At each
/// `Union(a, b)` it tries `a` first; if `a` does not fit in the remaining
/// width starting from the current column, it commits to `b`.
///
/// We pass the work to do as an explicit stack of `(indent, doc)` pairs;
/// in Haskell this is the spine of the document under lazy evaluation.
pub fn best(width: i32, d: &Doc) -> SimpleDoc {
    fn go(width: i32, k: i32, work: Vec<(i32, Rc<Doc>)>) -> SimpleDoc {
        if work.is_empty() {
            return SimpleDoc::Empty;
        }
        let mut work = work;
        let (i, d) = work.pop().unwrap();
        match &*d {
            Doc::Nil => go(width, k, work),
            Doc::Concat(a, b) => {
                let mut work = work;
                work.push((i, b.clone()));
                work.push((i, a.clone()));
                go(width, k, work)
            }
            Doc::Nest(j, inner) => {
                let mut work = work;
                work.push((i + *j as i32, inner.clone()));
                go(width, k, work)
            }
            Doc::Text(s) => {
                let len = s.chars().count() as i32;
                let rest = go(width, k + len, work);
                SimpleDoc::SText(s.clone(), Rc::new(rest))
            }
            Doc::Line => {
                let rest = go(width, i, work);
                SimpleDoc::SLine(i as usize, Rc::new(rest))
            }
            Doc::Union(a, b) => {
                let mut work_a = work.clone();
                work_a.push((i, a.clone()));
                let candidate = go(width, k, work_a);
                if fits(width - k, &candidate) {
                    candidate
                } else {
                    let mut work = work;
                    work.push((i, b.clone()));
                    go(width, k, work)
                }
            }
        }
    }
    go(width, 0, vec![(0, Rc::new(d.clone()))])
}

/// True iff the prefix of `s` up to the next newline fits in `w` columns.
pub fn fits(w: i32, s: &SimpleDoc) -> bool {
    let mut w = w;
    let mut s = s.clone();
    loop {
        if w < 0 {
            return false;
        }
        match s {
            SimpleDoc::Empty => return true,
            SimpleDoc::SLine(_, _) => return true,
            SimpleDoc::SText(t, rest) => {
                w -= t.chars().count() as i32;
                s = (*rest).clone();
            }
        }
    }
}

/// Convenience: render to a `String`.
pub fn pretty(width: i32, d: &Doc) -> String {
    let s = best(width, d);
    let mut out = String::new();
    render_simple(&s, &mut out);
    out
}
// #end

// #anchor: wadler_demo
/// A `let ... in ...` example, exactly as in Wadler's paper.
pub fn let_in(name: &str, value: Doc, body: Doc) -> Doc {
    group(concat(
        nest(
            4,
            concat(text(format!("let {} =", name)), concat(line(), value)),
        ),
        concat(line(), concat(text("in "), body)),
    ))
}
// #end

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_renders_empty() {
        assert_eq!(pretty(80, &nil()), "");
    }

    #[test]
    fn text_renders_text() {
        assert_eq!(pretty(80, &text("hello")), "hello");
    }

    #[test]
    fn flat_let_when_fits() {
        let d = let_in("x", text("1"), text("x + 1"));
        assert_eq!(pretty(80, &d), "let x = 1 in x + 1");
    }

    #[test]
    fn broken_let_when_narrow() {
        let d = let_in("x", text("1"), text("x + 1"));
        let s = pretty(5, &d);
        assert!(s.contains('\n'), "expected break in {:?}", s);
    }
}
