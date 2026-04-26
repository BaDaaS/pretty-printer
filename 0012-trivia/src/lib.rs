//! Course 0012 - Trivia, comments, and concrete syntax.
//!
//! Pretty-printers are easy on a stripped AST and hard on a *real*
//! source file: comments, doc comments, blank lines, attributes, and
//! "trailing" tokens (commas, semicolons) all need to be preserved or
//! at least re-emitted in the right place.
//!
//! This course defines the *trivia* model used by the rest of the
//! course (System F lexer in 0013, parser in 0014) and proves the
//! idempotence and parse-roundtrip properties on a small corpus.

pub mod exercises;
pub mod solutions;

// #anchor: trivia_kind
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
// #end

// #anchor: token_with_trivia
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
// #end

// #anchor: cst_vs_ast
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
// #end

// #anchor: idempotence_property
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
// #end

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idempotent_identity_works() {
        let id = |s: &str| s.to_string();
        assert!(check_idempotent(id, &["foo", "bar"]).is_ok());
    }

    #[test]
    fn roundtrip_identity_works() {
        let id = |s: &str| s.to_string();
        let parse = |s: &str| Ok::<String, String>(s.to_string());
        assert!(check_roundtrip(id, parse, &["foo"]).is_ok());
    }
}
