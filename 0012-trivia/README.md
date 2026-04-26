# 0012 - Trivia, comments, and concrete syntax

## Goal

Bridge the gap between an algorithmic pretty-printer (which operates on
a stripped `Doc`) and a *real* code formatter (which has to preserve
comments, blank lines, and other "trivia"). Define the trivia model,
the CST/AST distinction, and the two correctness properties every
formatter must satisfy.

## Trivia

```rust fromFile:src/lib.rs#trivia_kind
/// Trivia: insignificant tokens for the parser, significant for the
/// formatter. Each trivia knows its source span so we can attach it to
/// the surrounding "real" tokens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trivia {
    /// One or more spaces and/or tabs.
    Whitespace(String),
    /// One or more `\n` (or `\r\n`).
    Newline { count: usize },
    /// `// ...`
    LineComment(String),
    /// `/* ... */`
    BlockComment(String),
    /// `///` doc comment.
    DocComment(String),
}
```

A *trivium* is a token the parser ignores (whitespace, comment) but the
formatter must keep. The `Trivia` enum here covers the cases we care
about for a System F pretty-printer.

## Tokens carry trivia

```rust fromFile:src/lib.rs#token_with_trivia
/// A "real" token with its leading and trailing trivia. Inspired by the
/// Roslyn (C#) and Rust-Analyzer green-tree designs.
///
/// Convention: trivia is attached to the *next* token (leading) by default.
/// Trailing trivia stops at the first newline so `if x { // comment` keeps
/// the comment on the same line as the `{`.
#[derive(Debug, Clone)]
pub struct TokenT<K> {
    pub kind: K,
    pub text: String,
    pub leading: Vec<Trivia>,
    pub trailing: Vec<Trivia>,
}
```

This shape comes from
[Roslyn][roslyn-greentree] (the C# compiler) and is used in
[rust-analyzer's green tree][ra-greentree]. Each token has a
*leading* and *trailing* trivia list. The convention is

- *leading* trivia attaches to the next "real" token,
- *trailing* trivia stops at the first newline.

This split lets us keep `if x { // comment\n` together: the comment
is trailing trivia of `{`, and the newline ends the trailing region.

[roslyn-greentree]: https://github.com/dotnet/roslyn/blob/main/docs/wiki/Roslyn-Overview.md
[ra-greentree]: https://github.com/rust-lang/rust-analyzer/blob/master/docs/dev/syntax.md

## Concrete vs abstract syntax

```rust fromFile:src/lib.rs#cst_vs_ast
/// The two flavours of syntax tree.
///
/// - The *concrete* syntax tree (CST) keeps every token, including
///   parens, separators, and trivia. Lossless: a CST -> source -> CST
///   round-trip is the identity.
/// - The *abstract* syntax tree (AST) keeps only the meaningful
///   structure. Lossy: parens and many separators are dropped.
///
/// Modern formatters use a CST (or a green-tree like rust-analyzer)
/// because they need to re-emit comments at the right place. Compilers
/// usually use an AST because it is easier to type-check.
pub enum SyntaxKind {
    Concrete,
    Abstract,
}
```

A *concrete syntax tree* (CST) is *lossless*: the original source
characters can be reconstructed by walking the tree and concatenating
tokens with their trivia. An *abstract syntax tree* (AST) drops parens,
separators, and trivia.

| Use case            | CST | AST |
| ------------------- | --- | --- |
| Type checking       | -   | x   |
| Code generation     | -   | x   |
| Pretty-printer      | x   | x   |
| Refactoring         | x   | (x) |
| Linting (semantic)  | x   | x   |
| Linting (style)     | x   | -   |

Modern compilers (C#, Rust, OCaml, Lean) keep both: a green CST near
the parser and a typed AST after lowering.

## Two correctness properties

```rust fromFile:src/lib.rs#idempotence_property
/// The fundamental property a formatter must satisfy:
///
///   F(F(s)) == F(s)
///
/// For most formatters the right-hand side is trivially equal to a
/// fixed-point because the second pass observes only normalised input.
/// We cannot prove this for arbitrary `F` without inspecting its source,
/// so we test it by running `F` twice on a corpus.
pub fn check_idempotent<F>(f: F, corpus: &[&str]) -> Result<(), String>
where
    F: Fn(&str) -> String,
{
    for input in corpus {
        let once = f(input);
        let twice = f(&once);
        if once != twice {
            return Err(format!(
                "non-idempotent on {:?}\n  first  = {:?}\n  second = {:?}",
                input, once, twice
            ));
        }
    }
    Ok(())
}

/// The *parse-roundtrip* property: parsing the formatted output gives
/// the same AST as parsing the input. Real implementations attach a
/// `parse: &str -> Result<Ast>` and an `Ast: Eq`.
pub fn check_roundtrip<F, P, A>(f: F, parse: P, corpus: &[&str]) -> Result<(), String>
where
    F: Fn(&str) -> String,
    P: Fn(&str) -> Result<A, String>,
    A: PartialEq + std::fmt::Debug,
{
    for input in corpus {
        let formatted = f(input);
        let original_ast = parse(input).map_err(|e| format!("parse fail on {:?}: {}", input, e))?;
        let formatted_ast =
            parse(&formatted).map_err(|e| format!("parse fail after fmt: {}", e))?;
        if original_ast != formatted_ast {
            return Err(format!(
                "AST changed on {:?}:\n  before = {:?}\n  after  = {:?}",
                input, original_ast, formatted_ast
            ));
        }
    }
    Ok(())
}
```

- **Idempotence:** `F(F(s)) == F(s)`. Formally: `F` is a *fixed-point*
  function and `F(s)` lies in `F`'s image. As an algebraic statement:
  `F . F = F`. If this fails, every save in your editor flips the
  layout and trust evaporates.
- **Parse roundtrip:** `parse(F(s)) == parse(s)`. A *semantic* check:
  the formatter does not change the program, only its appearance.
  Stronger formulations require alpha-equivalence rather than equality.

Both properties are *checkable* by running the formatter on a corpus
and comparing. We use `check_idempotent` and `check_roundtrip` in
courses [0014](../0014-parser/README.md) onwards.

## Corner cases real formatters handle

- **Trailing commas.** `[1, 2, 3]` becomes `[1, 2, 3,]` when broken in
  many style guides. Adding/removing commas changes tokens but not the
  AST.
- **Block comments crossing AST boundaries.** `/* a */` between two
  expressions. Where does it attach?
- **Doc comments vs regular.** `///` and `/**` need to stay attached
  to the next declaration.
- **Conditional compilation.** `#[cfg(test)]` sections may not
  themselves type-check; the formatter must still process them.
- **Macros.** Expanding macros loses comments (course
  [0017](../0017-macros/README.md)).

## Stack and memory

CSTs are large. A 1 MB source file can produce a 5 to 10 MB CST in
naive representations. Modern green-tree designs:

- intern strings (each unique identifier stored once),
- intern node *shapes* (each `Add(_, _)` shape stored once),
- use 64-bit packed indices instead of pointers.

`rust-analyzer`'s green tree memory cost is about 4x the source.
Rowan, the underlying library, is a good Rust reference.

## Mathematical view

A formatter is a function `F : Source -> Source`. Properties to want:

- **Idempotence:** `F . F = F`. Image of `F` is the set of fixed
  points `Fix(F) = { s : F(s) = s }`.
- **Soundness:** `parse . F = parse`, where `parse : Source ->
  Maybe AST` is partial.
- **Surjectivity onto Fix(F):** every fixed point is reachable from
  some unformatted source. Together with idempotence this means `F`
  is a *projection* (a retraction) onto its fixed-point set.

In categorical language `F` is a *coreflective* embedding of `Source`
into the subcategory of "well-formatted" sources.

## Exercises

**Easy.** `detach_leading_comment(t)`: pop the first comment from
`t.leading` and return it.

**Medium.** `attach_trailing(tokens)`: split each token's trailing
trivia at the first newline and move the rest to the next token's
leading trivia.

**Hard.** *Comment movement.* Implement a refactor that swaps `a + b`
to `b + a`, preserving operand-attached comments and operator-
attached comments correctly. *Property test.* Generate a corpus of
nested-paren strings and verify idempotence under the identity
formatter.

## References

- [Roslyn / Microsoft.CodeAnalysis green-tree
  design][roslyn-greentree].
- [rust-analyzer green-tree spec][ra-greentree].
- Rowan crate for Rust:
  <https://github.com/rust-analyzer/rowan>.
- [Tree-sitter](https://tree-sitter.github.io/tree-sitter/), an
  incremental parser library that produces a CST suitable for
  formatters and editors.
- Carlo Ghezzi and Mehdi Jazayeri, *Programming Language Concepts*,
  3rd ed. (Wiley), chapter 2 for the CST/AST distinction.
