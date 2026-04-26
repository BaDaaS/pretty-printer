//! Course 0015 - Pretty-printer for System F.
//!
//! Theory references:
//! - Jean-Yves Girard, *Interpretation fonctionnelle et elimination des
//!   coupures de l'arithmetique d'ordre superieur*, PhD thesis, 1972.
//!   The original presentation of System F.
//! - John Reynolds, *Towards a theory of type structure*, Programming
//!   Symposium, Paris, 1974. The independent re-discovery.
//! - Benjamin Pierce, *Types and Programming Languages*, MIT Press,
//!   2002, chapters 23, 30.
//! - Frank Pfenning, *Lecture notes on System F*, CMU 15-814.
//!   <http://www.cs.cmu.edu/~fp/courses/15814-f18/lectures/12-systemf.pdf>
//!
//! System F (a.k.a. polymorphic lambda calculus, F2) extends the
//! simply-typed lambda calculus with universal types `forall A. T` and
//! type abstraction `BigLambda A. e`. It is the type theory of
//! parametric polymorphism. We pretty-print its terms.

pub mod exercises;
pub mod solutions;

use course_0006_lindig_2000::{concat, group, line, nest, text, Doc};
use course_0014_parser::{Expr, Kind, Type};

// #anchor: pretty_kind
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
// #end

// #anchor: pretty_type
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
// #end

// #anchor: pretty_expr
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
// #end

// #anchor: format_top
/// Top-level: parse + pretty-print + return the formatted string.
pub fn format(input: &str, width: usize) -> Result<String, String> {
    let e = course_0014_parser::parse(input)?;
    Ok(course_0006_lindig_2000::pretty(width, expr_to_doc(&e)))
}
// #end

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn print_lit() {
        assert_eq!(format("42", 80).unwrap(), "42");
    }

    #[test]
    fn print_lambda_short() {
        assert_eq!(format("\\x. x", 80).unwrap(), "\\x. x");
    }

    #[test]
    fn print_let_short() {
        let s = format("let x = 1 in x", 80).unwrap();
        assert!(s.contains("let") && s.contains("in"));
    }

    #[test]
    fn print_let_breaks_when_narrow() {
        let s = format("let xxxx = 1234 in xxxx", 8).unwrap();
        assert!(s.contains('\n'));
    }

    #[test]
    fn print_app() {
        assert_eq!(format("f x", 80).unwrap(), "f x");
    }

    #[test]
    fn print_forall_arrow() {
        let s = format("\\x : forall A. A -> A. x", 80).unwrap();
        assert!(s.contains("forall"));
        assert!(s.contains("->"));
    }

    #[test]
    fn idempotence_short() {
        let inputs = ["1", "x", "f x", "\\x. x", "let x = 1 in x"];
        for input in inputs {
            let once = format(input, 80).unwrap();
            let twice = format(&once, 80).unwrap();
            assert_eq!(once, twice, "non-idempotent on {}", input);
        }
    }
}
