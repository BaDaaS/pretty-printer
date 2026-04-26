//! Reference solutions for course 0005.

#[allow(unused_imports)]
use crate::{concat, group, line, nest, nil, text, Doc};

pub fn easy_softline() -> Doc {
    group(line())
}

pub fn medium_sep(xs: Vec<Doc>) -> Doc {
    if xs.is_empty() {
        return nil();
    }
    let mut iter = xs.into_iter();
    let mut acc = iter.next().unwrap();
    for d in iter {
        acc = concat(acc, concat(line(), d));
    }
    group(acc)
}

/// A counterexample to greedy optimality. The outer group's flat layout
/// would just barely fit, but only by leaving zero space for the inner
/// group's flat alternative; an optimal renderer would break the *outer*
/// group to give the inner group room. Greedy commits to outer-flat first
/// and then has to break the inner group instead.
pub fn hard_greedy_counterexample() -> Doc {
    let inner = group(concat(
        text("inner-aaaa"),
        concat(line(), text("inner-bbbb")),
    ));
    group(concat(
        text("outer "),
        concat(inner, concat(line(), text("outer-rest"))),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easy_softline_flat() {
        // softline always renders a single space when surrounded by text
        // small enough to fit.
        let d = concat(text("a"), concat(easy_softline(), text("b")));
        assert_eq!(crate::pretty(80, &d), "a b");
    }

    #[test]
    fn easy_softline_broken() {
        let d = concat(text("aaaa"), concat(easy_softline(), text("bbbb")));
        assert!(crate::pretty(5, &d).contains('\n'));
    }

    #[test]
    fn medium_sep_flat() {
        let d = medium_sep(vec![text("a"), text("b"), text("c")]);
        assert_eq!(crate::pretty(80, &d), "a b c");
    }

    #[test]
    fn medium_sep_broken() {
        let d = medium_sep(vec![text("aaaa"), text("bbbb"), text("cccc")]);
        let s = crate::pretty(5, &d);
        assert!(s.contains('\n'));
    }

    #[test]
    fn hard_constructs_doc() {
        let d = hard_greedy_counterexample();
        let _ = crate::pretty(20, &d);
    }
}
