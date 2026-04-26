//! Course 0001 - The naive printer.
//!
//! A first attempt at a printer that simply walks the AST and produces a
//! string. We will use it as a baseline and as a counterexample for every
//! later course.

pub mod exercises;
pub mod solutions;

use std::fmt;

// #anchor: expr_ast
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
// #end

// #anchor: naive_display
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
// #end

// #anchor: naive_with_indent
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
// #end

// #anchor: build_big_expression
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
// #end

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn naive_display_lit() {
        assert_eq!(Expr::Lit(7).to_string(), "7");
    }

    #[test]
    fn naive_display_add() {
        let e = Expr::Add(Box::new(Expr::Lit(1)), Box::new(Expr::Var("x".into())));
        assert_eq!(e.to_string(), "(1 + x)");
    }

    #[test]
    fn naive_display_app() {
        let e = Expr::App(
            Box::new(Expr::Var("f".into())),
            vec![Expr::Lit(1), Expr::Lit(2), Expr::Lit(3)],
        );
        assert_eq!(e.to_string(), "f(1, 2, 3)");
    }

    #[test]
    fn naive_with_indent_at_zero() {
        let e = Expr::Add(Box::new(Expr::Lit(1)), Box::new(Expr::Lit(2)));
        let s = naive_with_indent(&e, 0);
        assert!(s.contains('\n'));
        assert!(s.contains("1"));
        assert!(s.contains("2"));
    }

    #[test]
    fn long_sum_is_long() {
        let e = right_nested_sum(20);
        let s = e.to_string();
        // The naive Display always produces a single line.
        assert!(!s.contains('\n'));
        // It also blows up the width.
        assert!(s.len() > 60);
    }
}
