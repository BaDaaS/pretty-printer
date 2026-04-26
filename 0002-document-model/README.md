# 0002 - The document model

## Goal

Introduce the data structure that every algorithm in the next seven courses
operates on: the `Doc` IR. Build intuition by hand-constructing `Doc`s for
small expressions and watching their flat and broken layouts.

## The Doc IR

Six constructors:

```rust fromFile:src/lib.rs#doc_definition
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
```

The crucial constructor is `Group`. A `Group` says "render the inner
document flat if it fits, otherwise broken". This is how the same IR
expresses both layouts at once.

`Line` carries a `flat_alt`: the string that replaces the line break in flat
mode. The two most common cases are:

- `flat_alt = " "` (a soft space): the line is "soft", it disappears or
  becomes a space.
- `flat_alt = ""` (a true line-or-nothing): the line vanishes when flat.

In Wadler's original presentation `Line` always flattens to a single space.
The richer `flat_alt` is from Leijen's `wl-pprint` and is how every modern
implementation works.

## Smart constructors

Users construct documents through small helper functions:

```rust fromFile:src/lib.rs#smart_constructors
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
```

This keeps the `Rc<Doc>` plumbing inside the library. `concat`, `nest`, and
`group` correspond directly to Wadler's `<>`, `nest`, and `group`.

## Two trivial renderers

We do not yet have a real layout engine, but we can already render either
extreme.

The "always broken" renderer:

```rust fromFile:src/lib.rs#render_simple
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
```

The "always flat" renderer:

```rust fromFile:src/lib.rs#render_flat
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
```

These two functions establish the *meaning* of the IR in two limit cases.
Every later renderer must agree with `render_flat` on groups whose flat
form fits, and with `render_broken` on groups whose flat form does not fit.
This is what we mean when we say a renderer is *correct*.

## A worked example

A `let ... in ...` construct:

```rust fromFile:src/lib.rs#example_let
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
```

- Flat: `let x = 1 in x + 1` (one line).
- Broken: the body of the `let` and the `in` clause appear on separate
  lines, indented by four spaces.

The shape comes entirely from the `Doc`; the renderer does not know
anything about `let`.

## The algebraic laws

Wadler [Wadler1998] gives an equational specification. Reading them as Rust
identities (modulo our smart constructors):

| Law                                  | Meaning                          |
| ------------------------------------ | -------------------------------- |
| `concat(nil, x) = concat(x, nil) = x` | `Nil` is the identity.           |
| `concat(concat(x, y), z) = concat(x, concat(y, z))` | Associativity.   |
| `nest(0, x) = x`                     | Zero indent does nothing.        |
| `nest(i, nest(j, x)) = nest(i + j, x)` | Indents add.                   |
| `nest(i, nil) = nil`                 | Indenting nothing is nothing.    |
| `nest(i, text(s)) = text(s)`         | Indent only affects new lines.   |
| `group(x)` flattens to `flatten(x)`  | Specification of `group`.        |

These laws pin down the IR exactly. A renderer is "correct" if its output is
equal (under string equality) to the result of executing the laws.

In a dependently typed setting (Lean, Coq, Agda) you can prove these laws
hold of the renderer. In our Rust setting we test them with property-based
testing instead. We will build that infrastructure in course 0017.

## Doc as a free monoid

Mathematically `(Doc / =, concat, nil)` is a *monoid*: associative, with
identity. Adding `Group` and `Nest` makes it richer; specifically, the
sub-algebra generated by `text`, `concat`, `nil` is a *free monoid* over
strings, and `Group(d) = d \/ flatten(d)` adds non-determinism.

Hughes [Hughes1995] called the choice operator `<|>` and required the two
alternatives to be "equivalent flat layouts". Wadler tightened the
requirement: only the flat layout itself is considered an alternative. This
is what makes the algorithm linear time. (See course 0005.)

## Design choices in real formatters

- **Sharing.** `prettier` and `dprint` use a tagged-pointer IR, but the
  semantics is exactly our `Rc<Doc>` graph. Sharing matters because a
  measurement function could otherwise revisit the same node exponentially
  many times.
- **Variants of `Line`.** Beyond `flat_alt = " "` and `""`, real engines
  have a `HardLine` (always breaks) and a `LineSuffix` (deferred trailing
  newline). We will add these when we need them in course 0007.
- **Annotations.** Many formatters carry per-segment annotations (colour,
  semantic tag) so the renderer can produce styled output. We omit them
  here; they are an orthogonal extension.

## Exercises

**Easy.** Hand-construct a `Doc` for `f(x, y, z)` whose flat form is
`f(x, y, z)` and whose broken form puts each argument on its own line.

**Medium.** Implement `cat(parts)` (n-ary concat) and `intersperse(sep, xs)`
(insert `sep` between consecutive elements).

**Hard.** Implement `flat_width(d)`: compute the width of the flat layout
of `d` *without* actually building the string. This must respect `Group`
and `Nest`. It is the same recursion we will reuse inside Lindig's renderer
in course 0006.

## References

- [Wadler1998], Section 2, gives the laws.
- [Hughes1995], Section 3, uses the older algebra with `$$` (above).
- [Leijen2001], the source of `flat_alt`.
- For a categorical view: the `Doc` IR is the free non-deterministic monoid
  over text, lines, and indents.
