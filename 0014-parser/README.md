# 0014 - Parser for System F omega

## Goal

Build the parser for the language we will pretty-print, and along the
way revisit the major parsing techniques.

## A field guide to parsing techniques

| Technique | Lookahead | Algorithm | Pros | Cons | Real-world |
| --- | --- | --- | --- | --- | --- |
| LL(k) | k | top-down predictive | direct AST | left-recursion, k limit | ANTLR, JavaCC |
| LR(k) | k | bottom-up shift-reduce | handles left-recursion | hard to debug, large tables | yacc, bison, GHC |
| GLR | unbounded | LR with parallel stacks | handles ambiguity | overhead | Bison `--glr-parser`, Tree-sitter |
| Earley | unbounded | dynamic programming | accepts any CFG | O(n^3) worst | NLP, Marpa |
| PEG / packrat | unbounded | top-down with memo | composable | `\|` is ordered, no left-recursion w/o tricks | `pest`, `peg.js` |
| Recursive descent | hand | top-down | full control, great errors | manual | rustc, GHC, Lean |
| Pratt | hand | top-down + binding power | tight infix handling | manual | rustc, Wadler's papers, this course |

The classical references:

- LL(k): [Lewis & Stearns 1968][lls-pdf].
- LR(k): [Knuth 1965][knuth-pdf].
- GLR: [Tomita 1985].
- Earley: [Earley 1970][earley-pdf].
- PEG: [Ford 2004][ford-pdf].
- Pratt: [Pratt 1973][pratt-popl].
- LALR(1) tables: DeRemer 1969.

[lls-pdf]: https://www.sciencedirect.com/science/article/pii/S0019995868904153
[knuth-pdf]: https://www.sciencedirect.com/science/article/pii/S0019995865904262
[earley-pdf]: https://dl.acm.org/doi/10.1145/362007.362035
[ford-pdf]: https://bford.info/pub/lang/peg/
[pratt-popl]: https://dl.acm.org/doi/10.1145/512927.512931

For our pretty-printer purposes we want:

1. Full source position information (rules out parser generators that
   strip it).
2. Trivia preservation (rules out most parser generators).
3. Excellent error messages (rules out `bison`/`yacc`).
4. Direct correspondence with our pretty-printer (favours Pratt).

So we hand-write a *recursive-descent + Pratt* parser, the same
combination used by `rustc`, `clang`, `swiftc`, GHC, and Lean.

## AST

```rust fromFile:src/lib.rs#ast
/// AST for our small System F omega + macros language. Term-level
/// constructs and type-level constructs share a `Sort` so that we can
/// uniformly print kinds, types, and terms (course 0016).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Var(String),
    Lit(i64),
    /// `\x : T. body`. We do not yet require `T` (it can be inferred);
    /// keep it optional for the parser.
    Lam {
        param: String,
        ann: Option<Box<Type>>,
        body: Box<Expr>,
    },
    /// `\\A. body` (term-level type abstraction, System F's `Λ`).
    TyLam {
        param: String,
        kind: Option<Box<Kind>>,
        body: Box<Expr>,
    },
    /// `e1 e2`.
    App(Box<Expr>, Box<Expr>),
    /// `e [T]` (type application).
    TyApp(Box<Expr>, Box<Type>),
    /// `let x = e1 in e2`.
    Let {
        name: String,
        value: Box<Expr>,
        body: Box<Expr>,
    },
    /// `if c then t else e`.
    If(Box<Expr>, Box<Expr>, Box<Expr>),
    /// Infix operators are parsed as `App(App(Var(op), l), r)` for
    /// uniformity.
    Infix(Box<Expr>, String, Box<Expr>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    Var(String),
    /// `T1 -> T2`.
    Arrow(Box<Type>, Box<Type>),
    /// `forall A : K. T`.
    Forall {
        param: String,
        kind: Option<Box<Kind>>,
        body: Box<Type>,
    },
    /// `\\A : K. T`  (type-level lambda; F-omega).
    TyLam {
        param: String,
        kind: Option<Box<Kind>>,
        body: Box<Type>,
    },
    /// `T1 T2` (type-level application; F-omega).
    App(Box<Type>, Box<Type>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// `*`: the kind of types.
    Star,
    /// `K1 => K2`: the kind of type constructors.
    Arrow(Box<Kind>, Box<Kind>),
}
```

We separate `Expr`, `Type`, and `Kind` into three mutually recursive
trees, mirroring the three universes of System F omega.

## The parser

```rust fromFile:src/lib.rs#parser_state
/// A simple cursor over the token stream.
pub struct Parser {
    toks: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(toks: Vec<Token>) -> Self {
        Self { toks, pos: 0 }
    }

    fn peek(&self) -> &TokenKind {
        &self.toks[self.pos].kind
    }
    fn bump(&mut self) -> TokenKind {
        let k = self.toks[self.pos].kind.clone();
        self.pos += 1;
        k
    }
    fn eat(&mut self, k: &TokenKind) -> Result<(), String> {
        if self.peek() == k {
            self.bump();
            Ok(())
        } else {
            Err(format!("expected {:?}, got {:?}", k, self.peek()))
        }
    }
}
```

```rust fromFile:src/lib.rs#parser_pratt
/// Precedence (binding power) for infix operators.
fn infix_bp(op: &str) -> Option<(u8, u8)> {
    match op {
        "||" => Some((1, 2)),
        "&&" => Some((3, 4)),
        "==" | "!=" => Some((5, 5)),
        "<" | "<=" | ">" | ">=" => Some((6, 6)),
        "+" | "-" => Some((7, 8)),
        "*" | "/" => Some((9, 10)),
        _ => None,
    }
}

/// Pratt loop: parse an atom, then while the lookahead is an infix
/// operator with sufficient binding power, fold it in.
pub fn parse_expr(p: &mut Parser) -> Result<Expr, String> {
    parse_expr_bp(p, 0)
}

fn parse_expr_bp(p: &mut Parser, min_bp: u8) -> Result<Expr, String> {
    let mut lhs = parse_app(p)?;
    loop {
        let op = match p.peek() {
            TokenKind::Ident(s) => s.clone(),
            TokenKind::Star => "*".to_string(),
            _ => break,
        };
        let Some((l_bp, r_bp)) = infix_bp(&op) else {
            break;
        };
        if l_bp < min_bp {
            break;
        }
        p.bump();
        let rhs = parse_expr_bp(p, r_bp + 1)?;
        lhs = Expr::Infix(Box::new(lhs), op, Box::new(rhs));
    }
    Ok(lhs)
}

/// Function application is left-associative and tighter than infix
/// operators.
fn parse_app(p: &mut Parser) -> Result<Expr, String> {
    let mut head = parse_atom(p)?;
    loop {
        match p.peek() {
            TokenKind::LParen | TokenKind::UpperIdent(_) | TokenKind::Int(_) => {
                let arg = parse_atom(p)?;
                head = Expr::App(Box::new(head), Box::new(arg));
            }
            TokenKind::Ident(s) if infix_bp(s).is_none() => {
                let arg = parse_atom(p)?;
                head = Expr::App(Box::new(head), Box::new(arg));
            }
            TokenKind::LBracket => {
                p.bump();
                let ty = parse_type(p)?;
                p.eat(&TokenKind::RBracket)?;
                head = Expr::TyApp(Box::new(head), Box::new(ty));
            }
            _ => break,
        }
    }
    Ok(head)
}

fn parse_atom(p: &mut Parser) -> Result<Expr, String> {
    match p.peek().clone() {
        TokenKind::Int(n) => {
            p.bump();
            Ok(Expr::Lit(n))
        }
        TokenKind::Ident(s) | TokenKind::UpperIdent(s) => {
            p.bump();
            Ok(Expr::Var(s))
        }
        TokenKind::LParen => {
            p.bump();
            let e = parse_expr(p)?;
            p.eat(&TokenKind::RParen)?;
            Ok(e)
        }
        TokenKind::Lambda => {
            p.bump();
            let TokenKind::Ident(name) = p.bump() else {
                return Err("expected ident after \\".into());
            };
            let ann = if matches!(p.peek(), TokenKind::Colon) {
                p.bump();
                Some(Box::new(parse_type(p)?))
            } else {
                None
            };
            p.eat(&TokenKind::Dot)?;
            let body = parse_expr(p)?;
            Ok(Expr::Lam {
                param: name,
                ann,
                body: Box::new(body),
            })
        }
        TokenKind::BigLambda => {
            p.bump();
            let TokenKind::UpperIdent(name) = p.bump() else {
                return Err("expected upper ident after \\\\".into());
            };
            let kind = if matches!(p.peek(), TokenKind::Colon) {
                p.bump();
                Some(Box::new(parse_kind(p)?))
            } else {
                None
            };
            p.eat(&TokenKind::Dot)?;
            let body = parse_expr(p)?;
            Ok(Expr::TyLam {
                param: name,
                kind,
                body: Box::new(body),
            })
        }
        TokenKind::Let => {
            p.bump();
            let TokenKind::Ident(name) = p.bump() else {
                return Err("expected ident after let".into());
            };
            p.eat(&TokenKind::Equals)?;
            let value = parse_expr(p)?;
            p.eat(&TokenKind::In)?;
            let body = parse_expr(p)?;
            Ok(Expr::Let {
                name,
                value: Box::new(value),
                body: Box::new(body),
            })
        }
        TokenKind::If => {
            p.bump();
            let c = parse_expr(p)?;
            p.eat(&TokenKind::Then)?;
            let t = parse_expr(p)?;
            p.eat(&TokenKind::Else)?;
            let e = parse_expr(p)?;
            Ok(Expr::If(Box::new(c), Box::new(t), Box::new(e)))
        }
        other => Err(format!("unexpected {:?}", other)),
    }
}
```

The Pratt loop: at each step, parse a tight atom, then while the
next token is an infix operator with sufficient binding power, fold
it in. The key insight is the asymmetric pair `(l_bp, r_bp)`:
left-binding-power for the *outer* comparison, right-binding-power for
the *recursive call*. Asymmetric BPs encode associativity.

## Type and kind parsers

```rust fromFile:src/lib.rs#parse_type
pub fn parse_type(p: &mut Parser) -> Result<Type, String> {
    let l = parse_type_atom(p)?;
    // App is left-associative for types too.
    let mut head = l;
    loop {
        match p.peek() {
            TokenKind::UpperIdent(_) | TokenKind::LParen => {
                let r = parse_type_atom(p)?;
                head = Type::App(Box::new(head), Box::new(r));
            }
            _ => break,
        }
    }
    if matches!(p.peek(), TokenKind::Arrow) {
        p.bump();
        let r = parse_type(p)?;
        Ok(Type::Arrow(Box::new(head), Box::new(r)))
    } else {
        Ok(head)
    }
}

fn parse_type_atom(p: &mut Parser) -> Result<Type, String> {
    match p.peek().clone() {
        TokenKind::UpperIdent(s) => {
            p.bump();
            Ok(Type::Var(s))
        }
        TokenKind::LParen => {
            p.bump();
            let t = parse_type(p)?;
            p.eat(&TokenKind::RParen)?;
            Ok(t)
        }
        TokenKind::Forall => {
            p.bump();
            let TokenKind::UpperIdent(name) = p.bump() else {
                return Err("expected upper ident after forall".into());
            };
            let kind = if matches!(p.peek(), TokenKind::Colon) {
                p.bump();
                Some(Box::new(parse_kind(p)?))
            } else {
                None
            };
            p.eat(&TokenKind::Dot)?;
            let body = parse_type(p)?;
            Ok(Type::Forall {
                param: name,
                kind,
                body: Box::new(body),
            })
        }
        TokenKind::BigLambda => {
            p.bump();
            let TokenKind::UpperIdent(name) = p.bump() else {
                return Err("expected upper ident after \\\\".into());
            };
            let kind = if matches!(p.peek(), TokenKind::Colon) {
                p.bump();
                Some(Box::new(parse_kind(p)?))
            } else {
                None
            };
            p.eat(&TokenKind::Dot)?;
            let body = parse_type(p)?;
            Ok(Type::TyLam {
                param: name,
                kind,
                body: Box::new(body),
            })
        }
        other => Err(format!("expected type, got {:?}", other)),
    }
}

pub fn parse_kind(p: &mut Parser) -> Result<Kind, String> {
    let l = parse_kind_atom(p)?;
    if matches!(p.peek(), TokenKind::DoubleArrow) {
        p.bump();
        let r = parse_kind(p)?;
        Ok(Kind::Arrow(Box::new(l), Box::new(r)))
    } else {
        Ok(l)
    }
}

fn parse_kind_atom(p: &mut Parser) -> Result<Kind, String> {
    match p.peek() {
        TokenKind::Star => {
            p.bump();
            Ok(Kind::Star)
        }
        TokenKind::LParen => {
            p.bump();
            let k = parse_kind(p)?;
            p.eat(&TokenKind::RParen)?;
            Ok(k)
        }
        other => Err(format!("expected kind, got {:?}", other)),
    }
}
```

```rust fromFile:src/lib.rs#parse_main
pub fn parse(input: &str) -> Result<Expr, String> {
    let toks = course_0013_lexer::lex(input).map_err(|e| format!("lex: {}", e))?;
    let mut p = Parser::new(toks);
    let e = parse_expr(&mut p)?;
    if !matches!(p.peek(), TokenKind::Eof) {
        return Err(format!("trailing tokens: {:?}", p.peek()));
    }
    Ok(e)
}
```

## Theory: context-free grammars and the Chomsky hierarchy

The grammar of System F omega (and most programming languages) is
*context-free* (CFG, level 2 of [Chomsky's hierarchy][chomsky]):
the productions are `A -> alpha` where `A` is a single non-terminal
and `alpha` is any sequence of terminals and non-terminals. CFGs are
recognised by *pushdown automata*.

[chomsky]: https://en.wikipedia.org/wiki/Chomsky_hierarchy

A few special subclasses:

- **LL(1)** grammars have unique productions decidable from one token
  of lookahead. Most hand-written parsers target LL(1) or LL(*).
- **LR(1)** grammars admit a *deterministic* shift-reduce parser. The
  Knuth construction can blow up the parser table (millions of states),
  hence the practical compromises *LALR(1)* and *SLR(1)*.
- **Operator-precedence** grammars: a subset of CFG handled by Pratt
  in linear time without parser tables.

## Connection to the pretty-printer

The dual of parsing-with-precedence is unparsing-with-precedence
(course [0010](../0010-precedence-ramsey/README.md)). The same
binding-power numbers used by the parser drive the parens decision
in the printer. This is why a roundtrip
`source -> parse -> pretty-print -> source'` produces `source' = source`
modulo whitespace.

## Stack and memory

Recursive descent uses the call stack proportional to AST depth. For
deeply nested expressions (`((((1))))`) we overflow at depth ~50000.
Production parsers convert to an explicit stack to avoid the
limit; we keep the recursion for clarity.

| Parser     | Stack | Memory              |
| ---------- | ----- | ------------------- |
| Recursive descent | call stack, O(depth) | O(n) AST  |
| Pratt      | same  | same                |
| LR with table | O(n) parser stack | O(n) AST + table |
| Earley     | O(n)  | O(n^2) chart        |
| GLR        | O(n)  | O(n^k), k = ambiguity degree |

## Error recovery

Real parsers must *recover* from errors and continue, not abort. The
common strategies:

- **Panic mode.** Skip tokens until a synchronisation point (`;`,
  `}`, `let`, `fn`).
- **Phrase-level recovery.** Attempt to insert/delete a token to
  satisfy the grammar.
- **Tree-sitter-style.** Build a partial CST with `ERROR` nodes;
  formatters can still operate on it.

We touch error recovery in exercise hard.1.

## Real-world parsers

- **rustc**: hand-written recursive descent + Pratt in `compiler/rustc_parse`.
- **GHC**: hand-written for the lexer, [Happy][happy] (LALR) for the
  grammar.
- **swift**: Swift Syntax library is a hand-written recursive descent
  emitting a CST.
- **Lean 4**: parser combinators with extensible syntax.
- **Tree-sitter**: GLR with on-demand lexer modes; produces a CST
  ideal for editors and formatters.

[happy]: https://www.haskell.org/happy/

## Exercises

**Easy.** Parse `\x. x` and return `"x"`.

**Medium.**
- *Application depth:* return the depth of the left-leaning `App`
  spine of `f a b c d`.
- *Bump count:* count tokens consumed for the input
  `1 + 2 + ... + n` and prove `O(n)`.

**Hard.**
- *Error recovery:* split at `;` and parse each segment, returning
  partial results.
- *Ambiguity:* construct a string with two valid parses (or argue
  that our grammar admits none).

## References

- [Pratt1973] *Top-down operator precedence*, [PDF][pratt-popl].
- [Knuth1965] *On the translation of languages from left to right*,
  [PDF][knuth-pdf].
- [Earley1970] *An efficient context-free parsing algorithm*,
  [PDF][earley-pdf].
- [Ford2004] *Parsing Expression Grammars*, [PDF][ford-pdf].
- Aho, Lam, Sethi, Ullman, *Compilers: Principles, Techniques, and
  Tools* ("dragon book"), 2nd ed., chapters 4 and 5.
- Andrew Appel, *Modern Compiler Implementation in ML* (or in C, in
  Java), chapters 3 and 4.
- matklad, *Simple but Powerful Pratt Parsing*,
  <https://matklad.github.io/2020/04/13/simple-but-powerful-pratt-parsing.html>.
- Tree-sitter docs: <https://tree-sitter.github.io/tree-sitter/>.
