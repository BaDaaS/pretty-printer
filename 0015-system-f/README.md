# 0015 - Pretty-printer for System F

## Goal

Combine the [parser of course 0014](../0014-parser/README.md) with the
[Lindig engine of course 0006](../0006-lindig-2000/README.md) into a
real pretty-printer for System F. This is the first time we produce
*formatted source code* end-to-end.

## Theory: System F

System F (a.k.a. polymorphic lambda calculus, F2, second-order lambda
calculus) was discovered independently by

- [Jean-Yves Girard][girard-thesis] (1972, in his PhD thesis on
  cut-elimination for higher-order arithmetic),
- [John Reynolds][reynolds-towards] (1974, in *Towards a theory of
  type structure*).

[girard-thesis]: https://en.wikipedia.org/wiki/Jean-Yves_Girard
[reynolds-towards]: https://www.sciencedirect.com/science/article/pii/B9780080175256500166

The grammar:

```
T ::= A | T -> T | forall A. T

e ::= x | \x : T. e | e1 e2 | BigLambda A. e | e [T]
```

Two binders:

- *term abstraction* `\x : T. e` introduces a value variable.
- *type abstraction* `BigLambda A. e` introduces a type variable.

Two applications:

- *term application* `e1 e2` (the usual).
- *type application* `e [T]` instantiates a polymorphic value.

The only typing rule for type abstraction:

```
Gamma, A type |- e : T
----------------------
Gamma |- BigLambda A. e : forall A. T
```

(See [Pierce, TAPL chapter 23][tapl] for the full system.)

[tapl]: https://www.cis.upenn.edu/~bcpierce/tapl/

The parameters are sometimes printed as Greek letters (`Λ` for
big-lambda, `∀` for forall). We use ASCII `\\` and `forall`.

## Pretty-printing kinds, types, and expressions

Three sorts, three printers:

```rust fromFile:src/lib.rs#pretty_kind
/// Pretty-print a kind. Kinds are very small but we still need parens
/// to handle `(* => *) => *` correctly.
pub fn kind_to_doc(k: &Kind) -> Doc {
    match k {
        Kind::Star => text("*"),
        Kind::Arrow(l, r) => {
            // Right-associative.
            let lhs = match **l {
                Kind::Arrow(_, _) => concat(text("("), concat(kind_to_doc(l), text(")"))),
                _ => kind_to_doc(l),
            };
            concat(lhs, concat(text(" => "), kind_to_doc(r)))
        }
    }
}
```

```rust fromFile:src/lib.rs#pretty_type
/// Pretty-print a type. Note the precedence rule: `Forall` and `TyLam`
/// extend as far right as possible (low precedence), `Arrow` is
/// right-associative, `App` is left-associative and binds tightest.
pub fn type_to_doc(t: &Type) -> Doc {
    type_prec(t, 0)
}

const PREC_FORALL: u8 = 1;
const PREC_ARROW: u8 = 2;
const PREC_APP: u8 = 3;
const PREC_ATOM: u8 = 4;

fn type_prec(t: &Type, outer: u8) -> Doc {
    let (d, mine) = match t {
        Type::Var(s) => (text(s.clone()), PREC_ATOM),
        Type::Arrow(l, r) => {
            let d = group(concat(
                type_prec(l, PREC_ARROW + 1),
                concat(line(), concat(text("-> "), type_prec(r, PREC_ARROW))),
            ));
            (d, PREC_ARROW)
        }
        Type::Forall { param, kind, body } => {
            let header = match kind {
                Some(k) => text(format!("forall {} : {}.", param, render_inline_kind(k))),
                None => text(format!("forall {}.", param)),
            };
            let d = group(nest(
                2,
                concat(header, concat(line(), type_prec(body, PREC_FORALL))),
            ));
            (d, PREC_FORALL)
        }
        Type::TyLam { param, kind, body } => {
            let header = match kind {
                Some(k) => text(format!("\\\\{} : {}.", param, render_inline_kind(k))),
                None => text(format!("\\\\{}.", param)),
            };
            let d = group(nest(
                2,
                concat(header, concat(line(), type_prec(body, PREC_FORALL))),
            ));
            (d, PREC_FORALL)
        }
        Type::App(l, r) => {
            let d = group(concat(
                type_prec(l, PREC_APP),
                concat(line(), type_prec(r, PREC_ATOM)),
            ));
            (d, PREC_APP)
        }
    };
    if mine < outer {
        concat(text("("), concat(d, text(")")))
    } else {
        d
    }
}

fn render_inline_kind(k: &Kind) -> String {
    course_0006_lindig_2000::pretty(80, kind_to_doc(k))
}
```

```rust fromFile:src/lib.rs#pretty_expr
/// Pretty-print an expression. We follow Wadler's style: each binder
/// (`\x.`, `\\A.`, `let`, `if`) is a `group` with `nest(2, ...)`, so the
/// body fits on one line if possible and otherwise indents under the
/// header.
pub fn expr_to_doc(e: &Expr) -> Doc {
    expr_prec(e, 0)
}

const E_PREC_LAM: u8 = 1;
const E_PREC_INFIX: u8 = 2;
const E_PREC_APP: u8 = 3;
const E_PREC_ATOM: u8 = 4;

fn expr_prec(e: &Expr, outer: u8) -> Doc {
    let (d, mine) = match e {
        Expr::Var(s) => (text(s.clone()), E_PREC_ATOM),
        Expr::Lit(n) => (text(n.to_string()), E_PREC_ATOM),
        Expr::Lam { param, ann, body } => {
            let header = match ann {
                Some(t) => text(format!(
                    "\\{} : {}.",
                    param,
                    course_0006_lindig_2000::pretty(80, type_to_doc(t))
                )),
                None => text(format!("\\{}.", param)),
            };
            let d = group(nest(
                2,
                concat(header, concat(line(), expr_prec(body, E_PREC_LAM))),
            ));
            (d, E_PREC_LAM)
        }
        Expr::TyLam { param, kind, body } => {
            let header = match kind {
                Some(k) => text(format!("\\\\{} : {}.", param, render_inline_kind(k))),
                None => text(format!("\\\\{}.", param)),
            };
            let d = group(nest(
                2,
                concat(header, concat(line(), expr_prec(body, E_PREC_LAM))),
            ));
            (d, E_PREC_LAM)
        }
        Expr::App(f, a) => {
            let d = group(concat(
                expr_prec(f, E_PREC_APP),
                concat(line(), expr_prec(a, E_PREC_ATOM)),
            ));
            (d, E_PREC_APP)
        }
        Expr::TyApp(f, t) => {
            let inline_t = course_0006_lindig_2000::pretty(80, type_to_doc(t));
            (
                group(concat(
                    expr_prec(f, E_PREC_APP),
                    concat(line(), text(format!("[{}]", inline_t))),
                )),
                E_PREC_APP,
            )
        }
        Expr::Let { name, value, body } => {
            let header = text(format!("let {} =", name));
            let d = group(concat(
                nest(
                    4,
                    concat(header, concat(line(), expr_prec(value, E_PREC_LAM))),
                ),
                concat(line(), concat(text("in "), expr_prec(body, E_PREC_LAM))),
            ));
            (d, E_PREC_LAM)
        }
        Expr::If(c, t, e) => {
            let d = group(concat(
                concat(text("if "), expr_prec(c, E_PREC_LAM)),
                concat(
                    concat(line(), concat(text("then "), expr_prec(t, E_PREC_LAM))),
                    concat(line(), concat(text("else "), expr_prec(e, E_PREC_LAM))),
                ),
            ));
            (d, E_PREC_LAM)
        }
        Expr::Infix(l, op, r) => {
            let d = group(concat(
                expr_prec(l, E_PREC_INFIX),
                concat(
                    text(format!(" {}", op)),
                    concat(line(), expr_prec(r, E_PREC_INFIX + 1)),
                ),
            ));
            (d, E_PREC_INFIX)
        }
    };
    if mine < outer {
        concat(text("("), concat(d, text(")")))
    } else {
        d
    }
}
```

The `expr_prec` and `type_prec` functions thread an "outer precedence"
exactly like [Ramsey 1998](../0010-precedence-ramsey/README.md). The
levels:

| Level | Construct                | Examples              |
| ----- | ------------------------ | --------------------- |
| atom  | variables, literals, parens | `x`, `42`, `(e)`     |
| app   | function application       | `f x`, `e [T]`        |
| infix | operators                  | `1 + 2`               |
| lam   | binders                    | `\x. e`, `forall A. T`|

Lower-level constructs nested under higher-level ones get parenthesised
automatically.

## Top-level

```rust fromFile:src/lib.rs#format_top
/// Top-level: parse + pretty-print + return the formatted string.
pub fn format(input: &str, width: usize) -> Result<String, String> {
    let e = course_0014_parser::parse(input)?;
    Ok(course_0006_lindig_2000::pretty(width, expr_to_doc(&e)))
}
```

`format(input, width)` parses `input`, builds a `Doc`, runs Lindig's
renderer, and returns the formatted string.

## Examples

```text
input:  \x. \y. \z. x y z
width:  80
output: \x. \y. \z. x y z

input:  \x. \y. \z. x y z
width:  10
output:
\x.
  \y.
    \z.
      x y z

input:  let x = 1 in let y = 2 in y
width:  80
output: let x = 1 in let y = 2 in y

input:  let x = 1 in let y = 2 in y
width:  10
output:
let x =
    1
in
let y =
    2
in y
```

## Idempotence and roundtrip

The two checks from course [0012](../0012-trivia/README.md) apply
directly:

- *Idempotence:* `format(format(s)) == format(s)` for all `s` in the
  corpus.
- *Roundtrip:* `parse(format(s)) == parse(s)` for all `s`.

Both are tested in the unit tests of this crate. We will harden them
in course [0018](../0018-final/README.md) with property-based testing.

## Stack and memory

The printer's recursive descent matches the AST depth. For Church-
encoded `2^n`-large terms the AST has `O(n)` nodes; the renderer's
work-list grows linearly. For a 1 MB program we expect ~10 MB of `Doc`.

Real Lean programs have terms thousands of nodes deep
(`Nat.succ (Nat.succ (... (Nat.succ Nat.zero) ...))` from `decide`
proofs); to handle these we will switch to the
[Chitil/Swierstra](../0008-chitil-swierstra/README.md) streaming
back-end in course 0018.

## Connection to real System F formatters

- **Coq/Rocq's printer.** Uses an Oppen-style box system on its CIC
  ASTs. <https://github.com/coq/coq/blob/master/printing/ppconstr.ml>.
- **Agda's printer.** Combinator-based, on top of Haskell's
  `prettyprinter`.
  <https://github.com/agda/agda/tree/master/src/full/Agda/Syntax/Concrete>.
- **Lean 4's printer.** Oppen-style, in the source under
  `src/Lean/PrettyPrinter`.

## Exercises

**Easy.** Compute the number of newlines in the formatted form of
`\x. \y. \z. x y z` at width 8.

**Medium.** *Roundtrip:* on a corpus of inputs verify that
`parse(format(s)) == parse(s)`.

**Hard.**
- *Church encoding:* pretty-print Church booleans and `not`.
- *let-in-let:* construct an example where our formatter and Wadler's
  classical `let_in` formatter would disagree on layout.

## References

- [Pierce2002] *Types and Programming Languages*, MIT Press,
  chapters 23 (System F), 30 (System F omega).
- [Pfenning] *Lecture notes on System F*, CMU 15-814,
  <http://www.cs.cmu.edu/~fp/courses/15814-f18/lectures/12-systemf.pdf>.
- [Girard1972] *Interpretation fonctionnelle...*, PhD thesis.
- [Reynolds1974] *Towards a theory of type structure*, Programming
  Symposium, Paris.
- [Wadler1989] *Theorems for free!*, FPCA. The "free theorems"
  consequence of System F's parametricity. We will use this in
  the property tests of course 0018.
  <https://homepages.inf.ed.ac.uk/wadler/papers/free/free.ps>.
