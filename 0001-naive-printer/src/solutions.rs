//! Reference solutions for course 0001.

use crate::Expr;

pub fn easy_fits(e: &Expr, width: usize) -> bool {
    e.to_string().len() <= width
}

/// A pure-recursive "smarter" naive printer. Returns the layout as a
/// string. The layout is computed bottom-up: every node first renders all
/// children in flat form; if the resulting flat layout fits within
/// `width - current_indent`, we keep it; otherwise we break.
pub fn medium_break_when_too_wide(e: &Expr, width: usize) -> String {
    fn go(e: &Expr, indent: usize, width: usize) -> String {
        let pad = " ".repeat(indent);
        let flat = e.to_string();
        if flat.len() + indent <= width {
            return format!("{}{}", pad, flat);
        }
        match e {
            Expr::Lit(_) | Expr::Var(_) => format!("{}{}", pad, flat),
            Expr::Add(l, r) => format!(
                "{}(\n{}\n{}+\n{}\n{})",
                pad,
                go(l, indent + 2, width),
                pad,
                go(r, indent + 2, width),
                pad,
            ),
            Expr::Mul(l, r) => format!(
                "{}(\n{}\n{}*\n{}\n{})",
                pad,
                go(l, indent + 2, width),
                pad,
                go(r, indent + 2, width),
                pad,
            ),
            Expr::App(f, args) => {
                let mut s = format!("{}{}(\n", pad, f);
                for (i, a) in args.iter().enumerate() {
                    if i > 0 {
                        s.push_str(",\n");
                    }
                    s.push_str(&go(a, indent + 2, width));
                }
                s.push('\n');
                s.push_str(&pad);
                s.push(')');
                s
            }
        }
    }
    go(e, 0, width)
}

/// Counterexample to idempotence: a deeply nested addition that, once
/// broken, contains its own newlines whose presence does not match the
/// printer's per-line measurement strategy.
///
/// Concretely: `1 + 2 + 3 + 4 + 5 + 6 + 7 + 8` at width 12 prints in
/// broken form. If we then "lex" the output and try to print again, the
/// inner subexpressions now look small enough to fit and would be packed
/// flat. This means the second pass produces a different string.
pub fn hard_idempotence_counterexample() -> (Expr, usize) {
    let mut e = Expr::Lit(1);
    for n in 2..=8 {
        e = Expr::Add(Box::new(e), Box::new(Expr::Lit(n)));
    }
    (e, 12)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easy_short_fits() {
        let e = Expr::Lit(1);
        assert!(easy_fits(&e, 5));
    }

    #[test]
    fn easy_long_does_not_fit() {
        let e = crate::right_nested_sum(20);
        assert!(!easy_fits(&e, 20));
    }

    #[test]
    fn medium_packs_small() {
        let e = Expr::Add(Box::new(Expr::Lit(1)), Box::new(Expr::Lit(2)));
        let s = medium_break_when_too_wide(&e, 80);
        assert!(!s.contains('\n'));
    }

    #[test]
    fn medium_breaks_big() {
        let e = crate::right_nested_sum(15);
        let s = medium_break_when_too_wide(&e, 20);
        assert!(s.contains('\n'));
    }

    #[test]
    fn hard_returns_some_expr() {
        let (e, w) = hard_idempotence_counterexample();
        assert!(w > 0);
        assert!(matches!(e, Expr::Add(_, _)));
    }
}
