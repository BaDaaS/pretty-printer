# 0007 - Leijen's combinators

## Goal

Add the *combinator library* on top of the [Lindig
core](../0006-lindig-2000/README.md). Daan Leijen's
[`wl-pprint`](https://hackage.haskell.org/package/wl-pprint) (2001) and its
modern descendant
[`prettyprinter`](https://hackage.haskell.org/package/prettyprinter) ship a
~50-combinator API on top of the Wadler/Lindig engine. This is the API
real formatters program against.

## What changes from course 0006

Two new constructors are added to the IR:

```rust fromFile:src/lib.rs#leijen_doc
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
```

- `HardLine` always breaks. Used for required line endings (statement
  terminators, `--` comments, etc.).
- `Align(d)` renders `d` indented to the *current column* rather than to
  the surrounding `Nest`. This is what enables `case ... of ...` style
  alignment in Haskell-flavoured formatters.

## The combinator menagerie

```rust fromFile:src/lib.rs#leijen_combinators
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
```

Most of these reduce to a few primitives:

- `softline` is `group(line)`, `softbreak` is `group(linebreak)`.
- `hsep` joins horizontally with spaces.
- `vsep` joins with `line` inside a `group`.
- `fillSep` joins with `softline`, packing as many as possible per line.
- `enclose_sep` is the workhorse for parenthesised lists.
- `hang(k, d)` is `align(nest(k, d))`.
- `indent(k, d)` adds `k` spaces in front and indents continuations.

Together they cover ~80% of typical AST-printing patterns.

## The renderer

```rust fromFile:src/lib.rs#leijen_render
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
```

Two changes from Lindig:

- `Line { flat_alt }` replaces the bare `Line`. The `flat_alt` lets
  `softbreak` flatten to nothing and `softline` flatten to a space.
- `Align(inner)` substitutes the *current column* for the indent argument.
  This is the only reason the renderer tracks `col`.

## Stack and memory analysis

- The work-list size is bounded by the height of the `Concat` tree, plus
  one entry per outer `Group/Nest/Align`. For a left-leaning document of
  depth `n` the worst case is `O(n)` which fits in heap easily, but a
  call-stack-recursive variant would overflow at `n ~ 50000`. Always use
  the explicit work-list.
- `fits` allocates a fresh `Vec<...>` per call. For a hot path you should
  reuse a scratch buffer (see exercise hard.2).
- `Rc<Doc>` makes sharing free; without sharing, building a 1 GB
  document costs 1 GB. Many real formatters intern frequent strings via
  `&'static str` to drop the allocation cost.

## Connection to real formatters

- [`prettyprinter`](https://hackage.haskell.org/package/prettyprinter): the
  modern Haskell library. Almost identical API.
- [`pretty_assertions`](https://crates.io/crates/pretty_assertions) uses a
  Wadler-style core internally for diff display.
- [`dprint-core`](https://github.com/dprint/dprint/tree/main/crates/core):
  has the same `softline`, `hardline`, `group`, `indent`, `hang`
  primitives.
- The OCaml `Format` module has `print_break`, `set_margin`, and box
  combinators that are essentially Leijen's primitives spelled differently.
- [`pretty.rs`](https://crates.io/crates/pretty) is a Wadler/Leijen Rust
  implementation by Marwes; nearly the same design.

## Exercises (interview style)

**Easy.** `parens(d)`, `brackets(d)`. Count allocations.

**Medium.**
- `cat(xs)`: like `vsep` but with no separator.
- *JSON pretty-printer:* given a small `Json` ADT, build a `Doc` whose
  flat layout is canonical compact JSON and whose broken layout indents
  by 2.

**Hard.**
- *Stack analysis:* return `max_worklist_depth(d)` as a function of the
  document. Useful when budgeting RAM for a 100 MB AST dump.
- *Optimisation:* implement `pretty_into(width, d, &mut String)` to reuse
  a scratch buffer and benchmark it on a 10000-element list.
- *LeetCode-style:* Lisp-style printer for an n-ary tree.

## References

- [Leijen2001] *PPrint: a prettier printer*, project page.
  <https://hackage.haskell.org/package/wl-pprint>
- [Wadler1998] *A prettier printer*,
  [PDF](https://homepages.inf.ed.ac.uk/wadler/papers/prettier/prettier.pdf).
- [`prettyprinter` documentation](https://hackage.haskell.org/package/prettyprinter).
- The [`pretty`](https://crates.io/crates/pretty) Rust crate's source is a
  Lindig + Leijen merge in ~600 lines.
