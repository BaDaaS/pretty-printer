# 0010 - Operator precedence and unparsing

## Goal

Solve the *minimum-parens* problem: given an expression tree, render it
as a string with as few parentheses as possible such that re-parsing
recovers the same tree. We follow [Norman Ramsey, *Unparsing Expressions
With Prefix and Postfix Operators*][ramsey-pdf] (1998).

[ramsey-pdf]: https://www.cs.tufts.edu/~nr/cs257/archive/norman-ramsey/unparse.pdf

## The problem

Pretty-printing an arithmetic expression is harder than it looks. For
`(1 + 2) * 3` we must keep the parens; for `1 + 2 + 3` we must not. The
rules:

- An operator with *lower* precedence inside one with higher precedence
  needs parens.
- An operator with *equal* precedence on the "wrong" side of an
  associative operator needs parens.
- A non-associative operator nested inside itself always needs parens.

Hand-written rules tend to over-parenthesise (cluttered output) or
under-parenthesise (incorrect output). Ramsey's algorithm is the
"minimum correct" rule.

## The algorithm

```rust fromFile:src/lib.rs#prec_ast
/// A small operator language: literals, prefix and postfix unary operators,
/// and binary infix operators. Each operator carries a *precedence* and an
/// *associativity*.
#[derive(Clone, Debug)]
pub enum Expr {
    Lit(i64),
    Var(String),
    Prefix(String, Box<Expr>),
    Postfix(Box<Expr>, String),
    Infix(Box<Expr>, String, Box<Expr>),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Assoc {
    Left,
    Right,
    Non,
}

#[derive(Clone, Copy, Debug)]
pub struct OpInfo {
    pub prec: u8,
    pub assoc: Assoc,
}
```

```rust fromFile:src/lib.rs#prec_lookup
/// A small fixture: standard arithmetic + a unary minus + a postfix `!`.
pub fn lookup(op: &str) -> OpInfo {
    match op {
        "||" => OpInfo {
            prec: 1,
            assoc: Assoc::Right,
        },
        "&&" => OpInfo {
            prec: 2,
            assoc: Assoc::Right,
        },
        "==" | "!=" => OpInfo {
            prec: 3,
            assoc: Assoc::Non,
        },
        "<" | "<=" | ">" | ">=" => OpInfo {
            prec: 4,
            assoc: Assoc::Non,
        },
        "+" | "-" => OpInfo {
            prec: 5,
            assoc: Assoc::Left,
        },
        "*" | "/" | "%" => OpInfo {
            prec: 6,
            assoc: Assoc::Left,
        },
        "^" => OpInfo {
            prec: 7,
            assoc: Assoc::Right,
        },
        // Prefix `-`, `!`
        "neg" => OpInfo {
            prec: 8,
            assoc: Assoc::Right,
        },
        "!" => OpInfo {
            prec: 9,
            assoc: Assoc::Left,
        }, // postfix
        _ => OpInfo {
            prec: 0,
            assoc: Assoc::Non,
        },
    }
}
```

```rust fromFile:src/lib.rs#prec_unparse
/// Render an [`Expr`] as a string, inserting parentheses only when
/// required by precedence and associativity.
///
/// Following Ramsey: each call carries the *outer precedence* and the
/// *side* on which the current expression sits in its parent. We
/// parenthesise iff the inner precedence is lower, or equal but on the
/// "wrong" side for the associativity.
pub fn unparse(e: &Expr) -> String {
    fn go(e: &Expr, outer: u8, side: Side) -> String {
        match e {
            Expr::Lit(n) => n.to_string(),
            Expr::Var(x) => x.clone(),
            Expr::Prefix(op, inner) => {
                let info = lookup(op);
                let inner_s = go(inner, info.prec, Side::Right);
                let s = format!("{}{}", display_prefix(op), inner_s);
                if needs_parens(info.prec, outer, side, info.assoc) {
                    format!("({})", s)
                } else {
                    s
                }
            }
            Expr::Postfix(inner, op) => {
                let info = lookup(op);
                let inner_s = go(inner, info.prec, Side::Left);
                let s = format!("{}{}", inner_s, op);
                if needs_parens(info.prec, outer, side, info.assoc) {
                    format!("({})", s)
                } else {
                    s
                }
            }
            Expr::Infix(l, op, r) => {
                let info = lookup(op);
                let ls = go(l, info.prec, Side::Left);
                let rs = go(r, info.prec, Side::Right);
                let s = format!("{} {} {}", ls, op, rs);
                if needs_parens(info.prec, outer, side, info.assoc) {
                    format!("({})", s)
                } else {
                    s
                }
            }
        }
    }
    go(e, 0, Side::Left)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Left,
    Right,
}

fn display_prefix(op: &str) -> &str {
    match op {
        "neg" => "-",
        other => other,
    }
}

/// The Ramsey rule: parens are required iff the inner precedence is
/// strictly lower than the outer, or equal but the inner sits on the
/// wrong side for its associativity.
fn needs_parens(inner: u8, outer: u8, side: Side, assoc: Assoc) -> bool {
    if inner < outer {
        return true;
    }
    if inner > outer {
        return false;
    }
    match (assoc, side) {
        (Assoc::Left, Side::Right) => true,
        (Assoc::Right, Side::Left) => true,
        (Assoc::Non, _) => true,
        _ => false,
    }
}
```

The recursion threads two parameters: the *outer precedence* (the
strength of the parent operator) and the *side* (whether the current
expression is the left or right child of its parent). At each node we
ask: "given my own precedence and associativity, do I need parens
relative to my parent?"

## Worked examples

| Expression          | Output      | Why                                |
| ------------------- | ----------- | ---------------------------------- |
| `1 + 2`             | `1 + 2`     | nothing nested                     |
| `(1 + 2) + 3`       | `1 + 2 + 3` | left-assoc, left child same-prec   |
| `1 + (2 + 3)`       | `1 + (2 + 3)` | left-assoc, right child same-prec needs parens |
| `(1 + 2) * 3`       | `(1 + 2) * 3` | lower-prec inside higher           |
| `2 ^ (3 ^ 4)`       | `2 ^ 3 ^ 4` | right-assoc, right child fine      |
| `(2 ^ 3) ^ 4`       | `(2 ^ 3) ^ 4` | right-assoc, left child needs parens |
| `(1 == 2) == 3`     | `(1 == 2) == 3` | non-assoc                          |

## Connection to Pratt parsing

The dual of Ramsey's unparser is [Pratt's *top-down operator precedence*
parser][pratt] (POPL 1973). Where Pratt threads "binding power" through
parsing, Ramsey threads "outer precedence" through printing. Both use
the same number to make the choice, which is why a printer round-trips
through a Pratt parser without changing semantics.

[pratt]: https://tdop.github.io/

We will use a Pratt parser in course
[0014](../0014-parser/README.md).

## Connection to formal language theory

A grammar with operator precedence is *ambiguous* in the formal sense:
the string `1 + 2 * 3` has two parse trees if we forget precedence.
Precedence and associativity are **disambiguation rules**: a partial
order on AST shapes that selects exactly one tree per string.

In Chomsky's hierarchy, expression grammars are context-free; with
precedence they become an *operator-precedence* grammar (a subclass
that admits linear-time bottom-up parsing).

## Real-world implementations

- **Lean 4** uses Pratt-style parsing via the `notation` and
  `infix`/`prefix` declarations. The corresponding pretty-printer is
  driven by the same `prec` annotations.
- **Haskell** parsers (Happy) annotate productions with `%left`,
  `%right`, `%nonassoc` and the parser generator inserts disambiguation
  rules.
- **rustfmt** tracks precedence in the `BinOpKind`/`UnOpKind` AST nodes
  and parens conservatively.

## Stack and memory analysis

Ramsey's algorithm is a *single-pass* recursive walk of the tree. The
stack depth equals the AST height, so deeply nested expressions
(`1 + 2 + 3 + ... + n`) overflow at `n ~ 50000` on a default stack. For
production code, convert to an explicit work-list as in course
[0006](../0006-lindig-2000/README.md).

## Exercises

**Easy.** Implement the `needs_parens_outer_inner(outer, inner, side)`
predicate as a stand-alone function (separate from the renderer).

**Medium.** *Canonicalise:* given an [`Expr`], return the minimal-paren
string that round-trips through your parser.

**Hard.** *Mixed prefix/infix.* Render `-x ^ 2` (no parens; `^` binds
tighter than unary `-`) and `(-x) ^ 2` (parens required).

## References

- [Ramsey1998] *Unparsing expressions with prefix and postfix operators*,
  [PDF][ramsey-pdf].
- [Pratt1973] *Top down operator precedence*, [text][pratt].
- For the parsing dual:
  [Pratt parsing tutorial in Rust by matklad](https://matklad.github.io/2020/04/13/simple-but-powerful-pratt-parsing.html).
- Aho, Sethi and Ullman, *Compilers: Principles, Techniques, and Tools*,
  chapter 4 ("syntax analysis"), for the grammar background.
