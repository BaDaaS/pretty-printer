//! Course 0014 - Parser for System F omega.
//!
//! Theory references:
//! - Vaughan R. Pratt, *Top down operator precedence*, POPL 1973.
//!   <https://tdop.github.io/>
//! - Donald E. Knuth, *On the translation of languages from left to
//!   right*, Information and Control 8(6), 1965, 607 to 639. (LR(k)
//!   parsing.)
//!   <https://www.sciencedirect.com/science/article/pii/S0019995865904262>
//! - Bryan Ford, *Parsing Expression Grammars: A Recognition-Based
//!   Syntactic Foundation*, POPL 2004.
//!   <https://bford.info/pub/lang/peg/>
//! - Jay Earley, *An efficient context-free parsing algorithm*, CACM
//!   1970, 13(2), 94 to 102.
//!   <https://dl.acm.org/doi/10.1145/362007.362035>
//!
//! We build a recursive-descent + Pratt parser. Pratt is *top-down*
//! parsing with *operator precedence* threaded as a "binding power"
//! integer.

pub mod exercises;
pub mod solutions;

use course_0013_lexer::{Token, TokenKind};

// #anchor: ast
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
// #end

// #anchor: parser_state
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
// #end

// #anchor: parser_pratt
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
// #end

// #anchor: parse_type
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
// #end

// #anchor: parse_main
pub fn parse(input: &str) -> Result<Expr, String> {
    let toks = course_0013_lexer::lex(input).map_err(|e| format!("lex: {}", e))?;
    let mut p = Parser::new(toks);
    let e = parse_expr(&mut p)?;
    if !matches!(p.peek(), TokenKind::Eof) {
        return Err(format!("trailing tokens: {:?}", p.peek()));
    }
    Ok(e)
}
// #end

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_lit() {
        let e = parse("42").unwrap();
        assert_eq!(e, Expr::Lit(42));
    }

    #[test]
    fn parse_lambda() {
        let e = parse("\\x. x").unwrap();
        assert!(matches!(e, Expr::Lam { .. }));
    }

    #[test]
    fn parse_app() {
        let e = parse("f x y").unwrap();
        // ((f x) y)
        match e {
            Expr::App(_, _) => {}
            _ => panic!("expected App"),
        }
    }

    #[test]
    fn parse_let() {
        let e = parse("let x = 1 in x").unwrap();
        assert!(matches!(e, Expr::Let { .. }));
    }

    #[test]
    fn parse_infix_precedence() {
        let e = parse("1 + 2 * 3").unwrap();
        // 1 + (2 * 3)
        if let Expr::Infix(_, op, rhs) = e {
            assert_eq!(op, "+");
            assert!(matches!(*rhs, Expr::Infix(_, ref op2, _) if op2 == "*"));
        } else {
            panic!("expected Infix");
        }
    }

    #[test]
    fn parse_forall_arrow() {
        let e = parse("\\x : forall A. A -> A. x").unwrap();
        match e {
            Expr::Lam { ann: Some(_), .. } => {}
            _ => panic!("expected Lam with type ann"),
        }
    }
}
