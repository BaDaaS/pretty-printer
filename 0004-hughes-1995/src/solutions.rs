//! Reference solutions for course 0004.

#[allow(unused_imports)]
use crate::{above, beside, choice, empty, text, Doc};

pub fn easy_punctuate(p: Doc, xs: Vec<Doc>) -> Doc {
    let mut iter = xs.into_iter();
    let Some(first) = iter.next() else {
        return empty();
    };
    let mut acc = first;
    for x in iter {
        acc = beside(beside(acc, p.clone()), x);
    }
    acc
}

pub fn medium_fcat(xs: Vec<Doc>) -> Doc {
    if xs.is_empty() {
        return empty();
    }
    let horizontal = xs.iter().cloned().reduce(beside).unwrap();
    let vertical = xs.into_iter().reduce(above).unwrap();
    choice(horizontal, vertical)
}

/// Compute the flattened layout (all `Above` replaced by single-space
/// `Beside`).
fn flatten(d: &Doc) -> String {
    match d {
        Doc::Empty => String::new(),
        Doc::Text(s) => s.clone(),
        Doc::Beside(a, b) => format!("{}{}", flatten(a), flatten(b)),
        Doc::Above(a, b) => format!("{} {}", flatten(a), flatten(b)),
        Doc::Nest(_, inner) => flatten(inner),
        Doc::Choice(a, _) => flatten(a),
    }
}

pub fn hard_check_choice_law(a: &Doc, b: &Doc) -> Result<(), String> {
    let fa = flatten(a);
    let fb = flatten(b);
    if fa == fb {
        Ok(())
    } else {
        Err(format!("flatten(a) = {:?}\nflatten(b) = {:?}", fa, fb))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easy_punctuate_three() {
        let d = easy_punctuate(text(", "), vec![text("a"), text("b"), text("c")]);
        assert_eq!(crate::render_naive(&d, 80), "a, b, c");
    }

    #[test]
    fn medium_fcat_horizontal_when_fits() {
        let d = medium_fcat(vec![text("a"), text("b"), text("c")]);
        assert_eq!(crate::render_naive(&d, 80), "abc");
    }

    #[test]
    fn medium_fcat_vertical_when_overflows() {
        let d = medium_fcat(vec![text("aaaa"), text("bbbb"), text("cccc")]);
        assert_eq!(crate::render_naive(&d, 5), "aaaa\nbbbb\ncccc");
    }

    #[test]
    fn hard_choice_law_holds_for_sep_pair() {
        let h = beside(beside(text("a"), text(" ")), text("b"));
        let v = above(text("a"), text("b"));
        // Hughes' actual law would compare flatten(h) and flatten(v) where
        // flatten replaces $$ with " ". Both yield "a b".
        assert!(hard_check_choice_law(&h, &v).is_ok());
    }

    #[test]
    fn hard_choice_law_rejects_mismatch() {
        let h = beside(text("a"), text("b"));
        let v = above(text("a"), text("c"));
        assert!(hard_check_choice_law(&h, &v).is_err());
    }
}
