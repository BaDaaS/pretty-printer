# 0004 - Hughes 1995

## Goal

Read John Hughes' 1995 paper *The design of a pretty-printing library* and
re-implement the API. Two ideas from this paper survive in every modern
formatter: combinator-style construction and the **non-deterministic choice
operator**.

## The setting

Hughes was teaching at the AFP summer school in Bastad, Sweden. He used
pretty-printing as a case study in API design. The paper is unusual in that
it spends as much time on what the *types* should be as on the algorithm.

His starting `Doc` API:

```rust fromFile:src/lib.rs#hughes_doc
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
```

The two new constructors compared to course 0002:

- `Above(a, b)` (paper: `$$`): puts `b` directly below `a`. The base column
  for `b` is the column where `a` *started*. This subsumes the
  "indent-then-newline" idiom.
- `Choice(a, b)` (paper: `<|>`): non-deterministic choice. The renderer
  picks whichever fits the page width. The two arguments must have the
  *same flat layout* so that the choice does not change the meaning of the
  document.

## Combinators

The paper builds an entire library of combinators on top of these
primitives.

```rust fromFile:src/lib.rs#hughes_combinators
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
```

`sep` is the canonical example: it lays out a list of documents either
side-by-side with single-space separators, or one above the next.

In the paper, additional helpers include `cat`, `fsep`, `hsep`, `hcat`,
`fcat`. They all reduce to combinations of `Beside`, `Above`, and `Choice`.

## Naive renderer

```rust fromFile:src/lib.rs#hughes_render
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
```

This implementation is **exponential** in the number of `Choice` nodes: it
recursively explores both branches. Hughes' paper presents an O(n)
implementation that uses *lazy evaluation* to avoid the exponential
blowup. Translating that algorithm to a strict language like Rust is
non-trivial and is exactly what Lindig 2000 (course 0006) does.

For now, the naive renderer is enough to develop intuition.

## Why two papers solved the same problem

Hughes' paper appeared first (1995). Wadler revisited it in 1998 with
*A prettier printer*, in which he argued the API was too large and the
laws underspecified. Wadler shrank the API to roughly six primitives
(course 0005) and gave a one-page implementation.

Hughes' choice operator survives in Wadler under the name `group`, with a
restriction: the two alternatives are always `flatten(d)` and `d`, not
arbitrary equivalent documents. This restriction is what makes the
algorithm linear-time without laziness.

In short:

| Aspect              | Hughes 1995              | Wadler 1998                  |
| ------------------- | ------------------------ | ---------------------------- |
| Choice              | arbitrary `a <\|> b`      | restricted to `flatten(d) \/ d` |
| Render              | linear with laziness     | linear (greedy)              |
| API size            | ~25 combinators          | ~7 primitives                |
| Above (`$$`)        | yes                      | no (use `Line` and `Nest`)   |

We will implement Wadler's strict version next.

## Hughes' algebraic laws

Hughes proves about a dozen laws for his combinators. The most useful are:

- `Above` is associative: `(a $$ b) $$ c = a $$ (b $$ c)`.
- `Beside` is associative.
- `Beside` distributes over `Above` on the left:
  `a <> (b $$ c) = (a <> b) $$ (nest_to_a c)`.
- `Choice` is commutative on equivalent flat layouts.

The right-distributivity of `Beside` over `Above` is a famous source of
bugs in `Doc` algebras: the column at which `b` starts depends on whether
`a` ends with a newline. Hughes' implementation is careful about this; so
must ours be.

## Connection to real formatters

- **Haskell `pretty-1.x`**: a literal port of Hughes' paper. The default
  pretty-printer for many years.
- **`Text.PrettyPrint.HughesPJ` in GHC**: still shipping. Renamed
  variants of `sep`, `fsep`, `hsep`, `cat`, `fcat`, `hcat` propagated to
  many language tools.
- **Idris 2**: uses Wadler-style now, but the early versions were Hughes.

## Exercises

**Easy.** Implement `punctuate(p, xs)`: insert separator `p` between
consecutive elements.

**Medium.** Implement `fcat(xs)`: like `sep`, but joins with no separator
when horizontal.

**Hard.** Encode Hughes' choice law as a runtime check:
`flatten(a) == flatten(b)` for any `Choice(a, b)`. Use it to validate that
your `sep` and `fcat` always satisfy the precondition.

## References

- [Hughes1995], the paper.
- [Wadler1998], for the comparison.
- The `Text.PrettyPrint.HughesPJ` documentation:
  https://hackage.haskell.org/package/pretty
