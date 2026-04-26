//! Course 0010 - Operator precedence and unparsing.
//!
//! References:
//! - Norman Ramsey, *Unparsing expressions with prefix and postfix
//!   operators*, Software: Practice and Experience 28(12), 1327 to 1356,
//!   1998.
//!   <https://www.cs.tufts.edu/~nr/cs257/archive/norman-ramsey/unparse.pdf>
//! - Vaughan R. Pratt, *Top down operator precedence*, POPL 1973.
//!   <https://tdop.github.io/>
//!
//! When pretty-printing an expression with operators we have to decide
//! when to insert parentheses. The rules look obvious in textbook
//! examples but get tricky once we mix prefix, postfix, infix, and
//! associativity.

pub mod exercises;
pub mod solutions;

pub mod tests_helpers {
    /// Re-export of [`crate::Side`] for use in exercises.
    #[derive(Clone, Copy, PartialEq, Eq)]
    pub enum Side {
        Left,
        Right,
    }
}

// #anchor: prec_ast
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
// #end

// #anchor: prec_lookup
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
// #end

// #anchor: prec_unparse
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
// #end

#[cfg(test)]
mod tests {
    use super::*;

    fn lit(n: i64) -> Box<Expr> {
        Box::new(Expr::Lit(n))
    }

    fn infix(l: Box<Expr>, op: &str, r: Box<Expr>) -> Box<Expr> {
        Box::new(Expr::Infix(l, op.to_string(), r))
    }

    #[test]
    fn lit_renders() {
        assert_eq!(unparse(&Expr::Lit(7)), "7");
    }

    #[test]
    fn left_assoc_no_parens() {
        // 1 + 2 + 3 = (1 + 2) + 3, no parens needed for the LHS.
        let e = infix(infix(lit(1), "+", lit(2)), "+", lit(3));
        assert_eq!(unparse(&e), "1 + 2 + 3");
    }

    #[test]
    fn left_assoc_right_needs_parens() {
        // 1 + (2 + 3): right child of left-assoc needs parens.
        let e = infix(lit(1), "+", infix(lit(2), "+", lit(3)));
        assert_eq!(unparse(&e), "1 + (2 + 3)");
    }

    #[test]
    fn higher_prec_no_parens_under_lower() {
        // 1 + 2 * 3
        let e = infix(lit(1), "+", infix(lit(2), "*", lit(3)));
        assert_eq!(unparse(&e), "1 + 2 * 3");
    }

    #[test]
    fn lower_prec_needs_parens_under_higher() {
        // (1 + 2) * 3
        let e = infix(infix(lit(1), "+", lit(2)), "*", lit(3));
        assert_eq!(unparse(&e), "(1 + 2) * 3");
    }

    #[test]
    fn right_assoc_pow() {
        // 2 ^ 3 ^ 4 = 2 ^ (3 ^ 4), no parens needed for the RHS.
        let e = infix(lit(2), "^", infix(lit(3), "^", lit(4)));
        assert_eq!(unparse(&e), "2 ^ 3 ^ 4");
    }

    #[test]
    fn non_assoc_needs_parens() {
        // (1 == 2) == 3
        let e = infix(infix(lit(1), "==", lit(2)), "==", lit(3));
        assert_eq!(unparse(&e), "(1 == 2) == 3");
    }
}
