# 0006 - Lindig 2000

## Goal

Re-implement [Wadler 1998][wadler-pdf] (course
[0005](../0005-wadler-1998/README.md)) using *strict* evaluation. This is
the version of the algorithm that ships in OCaml's `Format`, in
`dprint-core` (Rust), and in many compiler internals. The exposition
follows [Christian Lindig's *Strictly pretty*][lindig-pdf] (2000) closely.

[wadler-pdf]: https://homepages.inf.ed.ac.uk/wadler/papers/prettier/prettier.pdf
[lindig-pdf]: https://lindig.github.io/papers/strictly-pretty-2000.pdf

## Why we need Lindig at all

Wadler's `best` function is correct only if it is *lazy*. The Haskell
implementation builds a `SimpleDoc` incrementally; under lazy evaluation,
`fits` peeks at the first `O(w)` constructors and never forces the rest.
In a strict language a literal translation would build the full
`SimpleDoc` first and then test it, costing `O(n)` per choice and
`O(n^2)` overall.

[Lindig's][lindig-pdf] insight is that we never need to *materialise* the
candidate `SimpleDoc`. We can run `fits` directly against the work-list:
walk the constructors, decrement the budget, return on the first newline
or budget overflow.

## The algebra (unchanged)

```rust fromFile:src/lib.rs#lindig_doc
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
```

We keep `Group` as a real constructor, like in course
[0002](../0002-document-model/README.md), instead of expanding it to
`Union(flatten(d), d)` like Wadler. This is what every modern library does
([`prettyprinter`](https://hackage.haskell.org/package/prettyprinter),
`wl-pprint`, OCaml `Format`).

## The renderer

```rust fromFile:src/lib.rs#lindig_mode
/// Once a group's mode is decided we treat its contents under that mode.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Flat,
    Break,
}
```

```rust fromFile:src/lib.rs#lindig_format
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
```

The work-list is a `Vec<(indent, mode, Rc<Doc>)>`, processed back-to-front
so we can `push` for cheap. At each `Group(d)` we first try `Mode::Flat`
and ask `fits(remaining_width, trial, rest)`. If it returns true we commit
to flat; otherwise we commit to break.

The crucial efficiency: `fits` walks at most `O(w)` constructors before
returning, because either it sees a hard newline (return true) or it
exhausts the budget (return false).

## Complexity in three lines

- Each constructor is *visited* by the renderer at most twice: once by
  `fits` and once by the main loop.
- `fits` is bounded by `O(w)` constructors per call.
- Total work: `O(n + n * w) = O(n * w)`. In practice, much smaller, because
  groups whose flat form fits are decided in `O(1)` amortised time once we
  have walked their prefix.

This is essentially the same bound as Wadler's lazy algorithm.

## Practical notes

- **Don't recurse.** The Haskell version uses lazy spines; the Rust
  translation must use an explicit work-list, otherwise stack overflow on
  long documents. (`prettier`'s implementation has a long history of
  stack-related CVEs that motivated the explicit-stack rewrite.)
- **Sharing.** With `Rc<Doc>` the same sub-document may live under several
  groups. Lindig's `fits` does not memoise, but real implementations
  (`dprint-core`) memoise the answer for a `(width_remaining, doc_id)`
  key.
- **Hard newlines.** Real engines add a `HardLine` constructor that always
  breaks regardless of mode. We omit it here; see course
  [0007](../0007-leijen-2001/README.md).

## Connection to real-world formatters

- **OCaml `Format`** (`stdlib/format.ml`): documented as Oppen but the
  inner workings include exactly Lindig-style fits checks.
- [**dprint-core**](https://github.com/dprint/dprint/blob/main/crates/core/src/formatting/print.rs):
  the workhorse Rust engine for `dprint`, `prettier-rust-port`, and
  `ruff format`. The structure is recognisably this course's `pretty`
  function, plus a memoisation cache and a `HardLine` constructor.
- **Tweag's `topiary`** (Rust): another Lindig-style engine for
  Nickel/Ocaml/Bash.

## Exercises (exam- and interview-style)

The exercise file is `src/exercises.rs`.

**Easy.** Two straightforward warm-ups: implement `space()` and
`join_with_line(parts)`. State the time complexity of your construction
in a comment.

**Medium.**
- *Engineering judgement:* given a 2 GB Lean term on a 256 MB CI runner,
  which of [Oppen 1980](../0003-oppen-1980/README.md) or
  [Lindig 2000](#) do you pick, and why? (Answer encoded as
  `RendererChoice::Oppen` or `RendererChoice::Lindig`.)
- *Property test:* implement `flatten_eq(a, b)` so you can validate the
  invariant `flatten(group(d)) == flatten(d)` for every group in your
  documents.

**Hard.**
- *Memoisation:* turn the un-memoised `fits` into an O(n + w) version
  using identity-keyed (`Rc::as_ptr`) caching. Justify the bound on
  paper.
- *LeetCode-style:* given a balanced bracket string, build a `Doc` that
  pretty-prints the structure at width `w`.
- *Open-ended:* explain (in a doc-comment) why `fits` cannot be naively
  memoised on a single `(indent, mode)` key.

## References

- [Lindig2000] *Strictly pretty*, [PDF][lindig-pdf].
- [Wadler1998] *A prettier printer*, [PDF][wadler-pdf].
- [`prettyprinter`](https://hackage.haskell.org/package/prettyprinter)
  Haskell library (Wadler/Leijen merge).
- [dprint-core source](https://github.com/dprint/dprint/tree/main/crates/core).
- OCaml `Format` module documentation: <https://v2.ocaml.org/api/Format.html>.
