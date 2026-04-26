# 0005 - Wadler 1998

## Goal

Read [Philip Wadler's *A prettier printer*][wadler-pdf], understand the
algebraic specification, and re-implement the algorithm in strict Rust. By
the end of this course you will own a complete linear-time pretty-printer.

[wadler-pdf]: https://homepages.inf.ed.ac.uk/wadler/papers/prettier/prettier.pdf

## Wadler's contribution

In 1995, [Hughes' library][hughes-pdf] (course
[0004](../0004-hughes-1995/README.md)) had ~25 combinators and a half-page of
algebraic laws. Wadler argued the API was too large and the laws too loose:
choices could be arbitrary as long as their flat layouts agreed, and the
implementation depended on lazy evaluation in non-obvious ways.

Wadler's redesign is small enough to read in five minutes:

[hughes-pdf]: https://www.cs.tufts.edu/~nr/cs257/archive/john-hughes/pretty.pdf

```rust fromFile:src/lib.rs#wadler_doc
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
```

There are six constructors. Compared to course
[0002](../0002-document-model/README.md) the only differences are:

- `Line` is bare (it always flattens to a single space).
- `Union(a, b)` is the choice operator.
- There is no `Group`. It is a derived combinator: `group(d) = flatten(d)
  <|> d`.

The crucial *invariant* Wadler imposes on `Union(a, b)` is

> `flatten(a) == flatten(b)`,

i.e. the two alternatives differ only in line breaks, not in content. This
is what makes the algorithm correct and what permits the renderer to make a
greedy choice.

## Combinators

```rust fromFile:src/lib.rs#wadler_combinators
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
```

`flatten(d)` collapses every `Line` to a space and discards the right
operand of every `Union`. (See [Wadler1998] section 2.2.)

`group(d)` is the only way to introduce a `Union` in a well-formed
document. By construction, the invariant
`flatten(flatten(d)) == flatten(d)` holds.

## The renderer

Wadler's `best` function takes a width budget and a document, and produces
a `SimpleDoc`: a flat sequence of texts and hard newlines, no choices left
to make.

```rust fromFile:src/lib.rs#simple_doc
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
```

The main loop:

```rust fromFile:src/lib.rs#wadler_best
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
```

The Haskell version uses lazy evaluation to thread the work down the
spine; in Rust we maintain an explicit `Vec<(indent, Rc<Doc>)>` work-list.

The `fits(w, s)` function looks at the produced `SimpleDoc` until either
it sees a newline (in which case the prefix fits) or it runs out of width.
This is what makes the algorithm linear: the lookahead is bounded by `w`.

## Linear time, with caveats

The algorithm is O(n) under two conditions:

1. The `Doc` graph is *not* memoised - each `Union` is visited once.
2. `fits` returns in time bounded by `w`, not by the size of the
   `SimpleDoc`.

In practice both hold. The total work is the size of the document plus
the sum of the lookaheads, and lookaheads are bounded by `w` and never
overlap because once `fits` returns true we commit to the prefix.

[Lindig 2000][lindig-pdf] (course
[0006](../0006-lindig-2000/README.md)) gives a careful operational analysis
that translates to strict ML / Rust.

[lindig-pdf]: https://lindig.github.io/papers/strictly-pretty-2000.pdf

## A worked example

```rust fromFile:src/lib.rs#wadler_demo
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
```

`pretty(80, &let_in("x", text("1"), text("x + 1")))` returns
`let x = 1 in x + 1`. With width 5 the same document renders as

```text
let x =
    1
in x + 1
```

The `nest(4, ...)` introduces the four-space indent on the body.

## Why the algorithm is *greedy* and what that costs

`best` decides each `Union` independently, the moment it encounters it.
This is fine when every choice is locally optimal, but it can fail in
pathological documents where breaking an *outer* group would have allowed
an *inner* group to fit.

[Bernardy 2017][bernardy-pdf] (course
[0009](../0009-bernardy-2017/README.md)) shows a small counterexample and
proposes an O(n * w) algorithm that always finds the optimal layout. For
production use, Wadler's greedy algorithm wins on speed and the few cases
where it produces a sub-optimal layout are tolerable.

[bernardy-pdf]: https://jyp.github.io/pdf/Prettiest.pdf

## Connection to real formatters

- **`prettier`**: the JavaScript formatter is essentially Wadler's
  algorithm operating on a JSON `commands` IR. See
  [`commands.md`](https://github.com/prettier/prettier/blob/main/commands.md).
- **`dprint-core`** (Rust): a strict port of Wadler used by the `dprint`
  formatter family.
  <https://github.com/dprint/dprint/blob/main/crates/core/src/formatting/mod.rs>
- **Elm `elm-format`**: Wadler's algorithm in Haskell.
- **Idris 2**: uses [`prettyprinter`](https://hackage.haskell.org/package/prettyprinter),
  a modern Wadler/Leijen library.

## Exercises

**Easy.** Implement `softline = group(line)`. Soft lines are the most
common building block in real Wadler-style formatters.

**Medium.** Implement `sep(xs)`: lay `xs` out separated by [`line`]s,
inside a [`group`]. This is the same combinator as Hughes' `sep`
(course [0004](../0004-hughes-1995/README.md)) but in Wadler's algebra.

**Hard.** Construct a `Doc` for which Wadler's greedy `best` produces a
worse layout than the optimal one. (Reference [Bernardy2017].)

## References

- [Wadler1998] *A prettier printer*, [PDF][wadler-pdf].
- [Hughes1995] *The design of a pretty-printing library*, [PDF][hughes-pdf].
- [Lindig2000] *Strictly pretty*, [PDF][lindig-pdf].
- [Bernardy2017] *A pretty but not greedy printer*, [PDF][bernardy-pdf],
  [DOI](https://doi.org/10.1145/3110250).
- [`prettyprinter`](https://hackage.haskell.org/package/prettyprinter), the
  modern Haskell library that combines Wadler with Leijen's combinators.
