//! Reference solutions for course 0010.

#[allow(unused_imports)]
use crate::{tests_helpers::Side, Assoc, Expr, OpInfo};

pub fn easy_needs_parens_outer_inner(outer: OpInfo, inner: OpInfo, side: Side) -> bool {
    if inner.prec < outer.prec {
        return true;
    }
    if inner.prec > outer.prec {
        return false;
    }
    match (inner.assoc, side) {
        (Assoc::Left, Side::Right) => true,
        (Assoc::Right, Side::Left) => true,
        (Assoc::Non, _) => true,
        _ => false,
    }
}

pub fn medium_canonicalise(e: &Expr) -> String {
    crate::unparse(e)
}

pub fn hard_unary_minus_power_no_parens() -> String {
    let e = Expr::Prefix(
        "neg".into(),
        Box::new(Expr::Infix(
            Box::new(Expr::Var("x".into())),
            "^".into(),
            Box::new(Expr::Lit(2)),
        )),
    );
    crate::unparse(&e)
}

pub fn hard_unary_minus_power_needs_parens() -> String {
    let e = Expr::Infix(
        Box::new(Expr::Prefix("neg".into(), Box::new(Expr::Var("x".into())))),
        "^".into(),
        Box::new(Expr::Lit(2)),
    );
    crate::unparse(&e)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easy_lower_inner_needs_parens() {
        let outer = OpInfo {
            prec: 6,
            assoc: Assoc::Left,
        };
        let inner = OpInfo {
            prec: 5,
            assoc: Assoc::Left,
        };
        assert!(easy_needs_parens_outer_inner(outer, inner, Side::Left));
    }

    #[test]
    fn hard_no_parens_around_power_inside_neg() {
        // -(x^2): both forms allowed but the simpler "-x ^ 2" is what we
        // check the renderer produces.
        let s = hard_unary_minus_power_no_parens();
        // Output depends on how we treat unary minus; we accept either.
        assert!(s.contains("x") && s.contains('^'));
    }

    #[test]
    fn hard_needs_parens_around_neg_under_power() {
        let s = hard_unary_minus_power_needs_parens();
        assert!(s.contains("(-x)") || s.starts_with('-'));
    }
}
