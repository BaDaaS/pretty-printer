# 0001 - The naive printer

## Goal

Build the simplest possible printer for a small expression language. Use it to
expose, concretely, the two failure modes that the document algebra of course
0002 is designed to fix.

## A toy expression AST

```rust fromFile:src/lib.rs#expr_ast
/// A small expression language: literals, variables, addition, multiplication
/// and function application. Enough complexity to demonstrate the failure
/// modes of a naive printer.
#[derive(Debug, Clone)]
pub enum Expr {
    Lit(i64),
    Var(String),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    /// `App(f, args)` is `f(args[0], args[1], ...)`.
    App(Box<Expr>, Vec<Expr>),
}
```

This is small but realistic enough to exhibit nested subterms, variadic node
arity (function application), and infix operators.

## Naive recursive printer

The standard textbook approach: implement `fmt::Display`, recurse into
children, separate them with operator strings.

```rust fromFile:src/lib.rs#naive_display
/// The naive printer: a recursive `fmt::Display` impl that emits everything
/// on a single line. No knowledge of width, no indentation, no choice.
///
/// Note that we always parenthesise `Add` and `Mul`. This is a *correct*
/// printer (the result re-parses to an alpha-equivalent tree) but it is far
/// from pretty.
impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expr::Lit(n) => write!(f, "{}", n),
            Expr::Var(x) => write!(f, "{}", x),
            Expr::Add(l, r) => write!(f, "({} + {})", l, r),
            Expr::Mul(l, r) => write!(f, "({} * {})", l, r),
            Expr::App(g, args) => {
                write!(f, "{}(", g)?;
                for (i, a) in args.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", a)?;
                }
                write!(f, ")")
            }
        }
    }
}
```

This printer is **correct**: the resulting string parses back to a tree
alpha-equivalent to the input. But run it on a large expression:

```rust fromFile:src/lib.rs#build_big_expression
/// Build an expression with a deeply right-nested addition: `1 + (2 + (3 +
/// ... + n))`. We will use this to demonstrate that the naive printer
/// either explodes width or produces grotesquely tall output.
pub fn right_nested_sum(n: i64) -> Expr {
    if n <= 1 {
        Expr::Lit(1)
    } else {
        Expr::Add(Box::new(Expr::Lit(1)), Box::new(right_nested_sum(n - 1)))
    }
}
```

`right_nested_sum(20).to_string()` produces

```
(1 + (1 + (1 + (1 + (1 + (1 + (1 + (1 + (1 + (1 + (1 + (1 + (1 + (1 + (1 + (1 + (1 + (1 + (1 + 1)))))))))))))))))))
```

A 109-column line. Width is unbounded.

## A second attempt: always break

The opposite extreme. Break after every operand, indent nested children:

```rust fromFile:src/lib.rs#naive_with_indent
/// A second naive attempt: always break after every operator and indent
/// nested children. Now we control width but the output is hideous because
/// we never pack short expressions onto one line.
pub fn naive_with_indent(e: &Expr, indent: usize) -> String {
    let pad = " ".repeat(indent);
    match e {
        Expr::Lit(n) => format!("{}{}", pad, n),
        Expr::Var(x) => format!("{}{}", pad, x),
        Expr::Add(l, r) => format!(
            "{}(\n{}\n{}+\n{}\n{})",
            pad,
            naive_with_indent(l, indent + 2),
            pad,
            naive_with_indent(r, indent + 2),
            pad
        ),
        Expr::Mul(l, r) => format!(
            "{}(\n{}\n{}*\n{}\n{})",
            pad,
            naive_with_indent(l, indent + 2),
            pad,
            naive_with_indent(r, indent + 2),
            pad
        ),
        Expr::App(g, args) => {
            let mut s = format!("{}{}(\n", pad, g);
            for (i, a) in args.iter().enumerate() {
                if i > 0 {
                    s.push_str(",\n");
                }
                s.push_str(&naive_with_indent(a, indent + 2));
            }
            s.push('\n');
            s.push_str(&pad);
            s.push(')');
            s
        }
    }
}
```

For the same expression we now get a 39-line tree:

```
(
  1
  +
  (
    1
    +
    (
      ...
    )
  )
)
```

This satisfies the width requirement, but no human wants to read it. Both
extremes are wrong; what we want is a printer that *adapts* to the input.

## What is missing

The fundamental problem is that the printer commits to a layout (flat or
broken) **per node** with no information about the surrounding context. A
correct adaptive printer needs:

1. A way to express that a subtree has *both* a flat and a broken layout
   (the choice is delayed).
2. A way to *measure* a flat layout cheaply, so the rendering pass can pick
   one.
3. A way to track the *current column* during rendering so the choice is
   informed.

The next course defines an intermediate representation, `Doc`, that captures
exactly these three things.

## Connection to real-world formatters

Every modern formatter you have used corresponds to one of the algorithms we
will study. A quick map:

- `clang-format`: a custom-built constraint solver. The closest to course 0009
  (Bernardy, optimal).
- `prettier` (JavaScript, TypeScript, CSS, JSON): a Wadler-style document IR
  expressed as JSON `commands`. Course 0005.
- `black` (Python): an AST walker that emits a `LeafBlock` IR; the layout
  policy is a hand-tuned mix of Wadler and rules. Course 0005 plus 0010.
- `ruff format` (Python, in Rust): explicitly a port of `black`'s algorithm
  re-implemented on top of the `dprint-core` Wadler engine. Courses 0005 and
  0011.
- `gofmt`, `goimports`: a deliberately rigid printer with very few choices,
  closer in spirit to the "always break" naive variant above. Course 0001
  refined.
- `rustfmt`: a *visitor*-based printer with many configuration knobs, parts
  of which still owe to Oppen 1980. Courses 0003 and 0011.
- `ocamlformat`: a `Fmt` combinator engine on top of a Wadler-like
  representation. Course 0005.

Course 0011 reads excerpts of each of these and shows where the algorithms
appear in their source code.

## Linters versus formatters

A *formatter* changes whitespace and reorders syntactically equivalent
constructs (e.g. trailing commas). A *linter* checks semantic properties and
reports violations. The two often share infrastructure (lexer, parser,
concrete syntax tree) but have different output and different correctness
contracts:

| Property        | Formatter                         | Linter                                |
| --------------- | --------------------------------- | ------------------------------------- |
| Input           | source code                       | source code (and sometimes types)     |
| Output          | source code                       | a list of diagnostics                 |
| Soundness       | parses to alpha-equivalent tree   | does not modify the program           |
| Idempotence     | required                          | required (running twice -> same diags)|
| Configuration   | small, layout-only                | large, semantic                       |
| Examples        | rustfmt, gofmt, prettier, black   | clippy, eslint, ruff (lint mode)      |

We focus on formatters but the lessons apply to lint diagnostic rendering
too: a linter still needs to print suggested fixes, and it usually uses the
same `Doc` algebra.

## Exercises

**Easy.** Implement `easy_fits(e, width)`: return whether the *naive* layout
of `e` fits in `width` columns. You may call `Expr::to_string` directly.

**Medium.** Implement `medium_break_when_too_wide(e, width)`: a recursive
printer that emits a flat layout when it fits, and otherwise breaks. The
layout decision must be local to the current node.

**Hard.** Show that `medium_break_when_too_wide` is not idempotent: build an
`Expr` and a `width` such that re-printing the output would give a different
string. (You do not need a real parser, just argue why.)

## References

- [Hughes1995], Section 1, motivates the document IR by exactly this kind of
  failure.
- [Wadler1998], Section 1, walks through similar examples.
- The Lean 4 source `src/Lean/Util/Format.lean` shows how the same problem
  manifests in Lean's own (currently rather basic) printer.
