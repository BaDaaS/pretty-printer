//! Course 0013 - Lexer for System F omega.
//!
//! Theory references:
//! - Aho, Sethi, Ullman, *Compilers: Principles, Techniques, and Tools*
//!   (the "dragon book"), 2nd ed., chapter 3.
//! - Stephen Kleene, *Representation of events in nerve nets and finite
//!   automata*, RAND Corporation Research Memorandum, 1951. The
//!   foundation of regular expressions and finite automata.
//!   <https://www.rand.org/pubs/research_memoranda/RM704.html>
//! - Ken Thompson, *Regular expression search algorithm*, CACM 1968.
//!   The first NFA-to-string-match algorithm.
//!   <https://dl.acm.org/doi/10.1145/363347.363387>
//!
//! A lexer is a function `&str -> Vec<Token>`. Mathematically, the set
//! of valid token strings is *regular* (level 3 of Chomsky's hierarchy)
//! and is recognised by a deterministic finite automaton (DFA) of size
//! linear in the alphabet of tokens.

pub mod exercises;
pub mod solutions;

// #anchor: token_kind
/// Tokens of System F omega plus a small macro layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    // Literals
    Int(i64),
    Ident(String),
    UpperIdent(String),
    // Keywords
    Lambda,    // \\
    BigLambda, // \\\\
    Forall,    // forall
    Let,
    In,
    If,
    Then,
    Else,
    Macro,
    Type,
    Star, // *  (kind of types)
    // Punctuation
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Arrow,       // ->
    DoubleArrow, // =>
    FatArrow,    // ==>
    Colon,
    Semicolon,
    Comma,
    Dot,
    Equals,
    // EOF
    Eof,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokenKind,
    pub start: usize,
    pub end: usize,
    pub leading_trivia: Vec<Trivia>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trivia {
    Whitespace(String),
    Newline,
    LineComment(String),
    BlockComment(String),
}
// #end

// #anchor: lex_main
/// Lex an entire source string. Returns `Ok(tokens)` ending with
/// [`TokenKind::Eof`] or `Err(message)` on unrecognised input.
///
/// The implementation is a *hand-written* DFA: each state corresponds
/// to a method that consumes characters and returns either a token or
/// the next state. A textbook implementation would generate the DFA
/// from regular expressions; we hand-write for clarity.
pub fn lex(input: &str) -> Result<Vec<Token>, String> {
    let bytes = input.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    while i < bytes.len() {
        let trivia_start = i;
        let mut trivia = Vec::new();
        i = consume_trivia(bytes, i, &mut trivia);
        if i >= bytes.len() {
            break;
        }
        let start = i;
        let (kind, next) = lex_one(bytes, i)?;
        i = next;
        out.push(Token {
            kind,
            start,
            end: i,
            leading_trivia: trivia,
        });
        let _ = trivia_start;
    }
    out.push(Token {
        kind: TokenKind::Eof,
        start: i,
        end: i,
        leading_trivia: Vec::new(),
    });
    Ok(out)
}

fn consume_trivia(bytes: &[u8], mut i: usize, out: &mut Vec<Trivia>) -> usize {
    while i < bytes.len() {
        let c = bytes[i];
        if c == b' ' || c == b'\t' {
            let start = i;
            while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
                i += 1;
            }
            out.push(Trivia::Whitespace(
                String::from_utf8_lossy(&bytes[start..i]).into_owned(),
            ));
        } else if c == b'\n' {
            i += 1;
            out.push(Trivia::Newline);
        } else if c == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            let start = i;
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            out.push(Trivia::LineComment(
                String::from_utf8_lossy(&bytes[start..i]).into_owned(),
            ));
        } else if c == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            let start = i;
            i += 2;
            while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            if i + 1 < bytes.len() {
                i += 2;
            }
            out.push(Trivia::BlockComment(
                String::from_utf8_lossy(&bytes[start..i]).into_owned(),
            ));
        } else {
            break;
        }
    }
    i
}

fn lex_one(bytes: &[u8], i: usize) -> Result<(TokenKind, usize), String> {
    let c = bytes[i];
    // Punctuation and operators
    match c {
        b'(' => return Ok((TokenKind::LParen, i + 1)),
        b')' => return Ok((TokenKind::RParen, i + 1)),
        b'{' => return Ok((TokenKind::LBrace, i + 1)),
        b'}' => return Ok((TokenKind::RBrace, i + 1)),
        b'[' => return Ok((TokenKind::LBracket, i + 1)),
        b']' => return Ok((TokenKind::RBracket, i + 1)),
        b':' => return Ok((TokenKind::Colon, i + 1)),
        b';' => return Ok((TokenKind::Semicolon, i + 1)),
        b',' => return Ok((TokenKind::Comma, i + 1)),
        b'.' => return Ok((TokenKind::Dot, i + 1)),
        b'*' => return Ok((TokenKind::Star, i + 1)), // also reused as multiplication via parse_kind logic
        b'\\' => {
            if i + 1 < bytes.len() && bytes[i + 1] == b'\\' {
                return Ok((TokenKind::BigLambda, i + 2));
            }
            return Ok((TokenKind::Lambda, i + 1));
        }
        b'-' => {
            if i + 1 < bytes.len() && bytes[i + 1] == b'>' {
                return Ok((TokenKind::Arrow, i + 2));
            }
            return Ok((TokenKind::Ident("-".into()), i + 1));
        }
        b'+' | b'/' | b'<' | b'>' | b'!' | b'&' | b'|' => {
            let nxt = bytes.get(i + 1).copied();
            let two = matches!(
                (c, nxt),
                (b'<', Some(b'='))
                    | (b'>', Some(b'='))
                    | (b'!', Some(b'='))
                    | (b'&', Some(b'&'))
                    | (b'|', Some(b'|'))
            );
            let len = if two { 2 } else { 1 };
            let s = std::str::from_utf8(&bytes[i..i + len]).unwrap().to_string();
            return Ok((TokenKind::Ident(s), i + len));
        }
        b'=' => {
            if i + 2 < bytes.len() && bytes[i + 1] == b'=' && bytes[i + 2] == b'>' {
                return Ok((TokenKind::FatArrow, i + 3));
            }
            if i + 1 < bytes.len() && bytes[i + 1] == b'>' {
                return Ok((TokenKind::DoubleArrow, i + 2));
            }
            return Ok((TokenKind::Equals, i + 1));
        }
        b'0'..=b'9' => {
            let mut j = i;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            let n: i64 = std::str::from_utf8(&bytes[i..j])
                .unwrap()
                .parse()
                .map_err(|e| format!("bad integer at {}: {}", i, e))?;
            return Ok((TokenKind::Int(n), j));
        }
        c if c.is_ascii_alphabetic() || c == b'_' => {
            let mut j = i;
            while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_') {
                j += 1;
            }
            let s = std::str::from_utf8(&bytes[i..j]).unwrap().to_string();
            let kind = match s.as_str() {
                "forall" => TokenKind::Forall,
                "let" => TokenKind::Let,
                "in" => TokenKind::In,
                "if" => TokenKind::If,
                "then" => TokenKind::Then,
                "else" => TokenKind::Else,
                "macro" => TokenKind::Macro,
                "type" => TokenKind::Type,
                _ if s.starts_with(|c: char| c.is_ascii_uppercase()) => TokenKind::UpperIdent(s),
                _ => TokenKind::Ident(s),
            };
            return Ok((kind, j));
        }
        _ => Err(format!("unexpected char `{}` at {}", c as char, i)),
    }
}
// #end

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(input: &str) -> Vec<TokenKind> {
        lex(input).unwrap().into_iter().map(|t| t.kind).collect()
    }

    #[test]
    fn lex_lambda() {
        let ks = kinds("\\x. x");
        assert_eq!(ks[0], TokenKind::Lambda);
        assert_eq!(ks[1], TokenKind::Ident("x".into()));
    }

    #[test]
    fn lex_forall() {
        let ks = kinds("forall A. A -> A");
        assert_eq!(ks[0], TokenKind::Forall);
        assert_eq!(ks[1], TokenKind::UpperIdent("A".into()));
        assert_eq!(ks[3], TokenKind::UpperIdent("A".into()));
        assert_eq!(ks[4], TokenKind::Arrow);
    }

    #[test]
    fn lex_keywords() {
        let ks = kinds("let in if then else");
        assert!(matches!(ks[0], TokenKind::Let));
        assert!(matches!(ks[1], TokenKind::In));
        assert!(matches!(ks[2], TokenKind::If));
    }

    #[test]
    fn lex_kind_star() {
        let ks = kinds("type X : * = X");
        assert_eq!(ks[3], TokenKind::Star);
    }

    #[test]
    fn lex_with_trivia() {
        let toks = lex("// hi\nx").unwrap();
        let x = &toks[0];
        assert!(matches!(x.kind, TokenKind::Ident(_)));
        assert!(x
            .leading_trivia
            .iter()
            .any(|t| matches!(t, Trivia::LineComment(_))));
    }
}
