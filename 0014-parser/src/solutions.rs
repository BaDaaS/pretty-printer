//! Reference solutions for course 0014.

#[allow(unused_imports)]
use crate::{parse, Expr, Kind, Type};

pub fn easy_id_param() -> String {
    let e = parse("\\x. x").unwrap();
    if let Expr::Lam { param, .. } = e {
        param
    } else {
        unreachable!()
    }
}

pub fn medium_app_depth(input: &str) -> usize {
    fn depth(e: &Expr) -> usize {
        match e {
            Expr::App(a, _) => 1 + depth(a),
            _ => 0,
        }
    }
    depth(&parse(input).unwrap())
}

pub fn medium_bump_count(n: usize) -> usize {
    // For "1 + 2 + ... + n":
    // - n integer atoms
    // - n - 1 infix operators
    // Total tokens (ignoring EOF): 2n - 1.
    if n == 0 {
        return 0;
    }
    2 * n - 1
}

pub fn hard_recover_at_semicolon(input: &str) -> Vec<Expr> {
    // Toy: split on top-level ';' and parse each chunk.
    input
        .split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .filter_map(|s| parse(s).ok())
        .collect()
}

pub fn hard_ambiguous_input() -> &'static str {
    // Our grammar uses the case of the first letter to distinguish
    // value identifiers from type identifiers; there is no real
    // ambiguity. The classical PL example is the C "typedef name"
    // problem, which we deliberately avoid.
    ""
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easy_returns_x() {
        assert_eq!(easy_id_param(), "x");
    }

    #[test]
    fn medium_depth_three() {
        assert_eq!(medium_app_depth("f a b c"), 3);
    }

    #[test]
    fn medium_bump_count_n_5() {
        assert_eq!(medium_bump_count(5), 9);
    }

    #[test]
    fn hard_recover_two_stmts() {
        let r = hard_recover_at_semicolon("1; 2");
        assert_eq!(r.len(), 2);
    }
}
