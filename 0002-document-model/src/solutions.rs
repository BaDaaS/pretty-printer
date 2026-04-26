//! Reference solutions for course 0002.

use crate::{concat, group, line, line_or_empty, nest, nil, text, Doc};

pub fn easy_call_three() -> Doc {
    group(concat(
        text("f("),
        concat(
            nest(
                4,
                concat(
                    line_or_empty(),
                    concat(
                        text("x,"),
                        concat(line(), concat(text("y,"), concat(line(), text("z,")))),
                    ),
                ),
            ),
            concat(line_or_empty(), text(")")),
        ),
    ))
}

pub fn medium_cat(parts: &[Doc]) -> Doc {
    let mut acc = nil();
    for d in parts.iter().rev() {
        acc = concat(d.clone(), acc);
    }
    acc
}

pub fn medium_intersperse(sep: Doc, xs: &[Doc]) -> Doc {
    if xs.is_empty() {
        return nil();
    }
    let mut acc = xs[xs.len() - 1].clone();
    for x in xs.iter().rev().skip(1) {
        acc = concat(x.clone(), concat(sep.clone(), acc));
    }
    acc
}

pub fn hard_flat_width(d: &Doc) -> usize {
    match d {
        Doc::Nil => 0,
        Doc::Text(s) => s.len(),
        Doc::Line { flat_alt } => flat_alt.len(),
        Doc::Concat(a, b) => hard_flat_width(a) + hard_flat_width(b),
        Doc::Nest(_, inner) => hard_flat_width(inner),
        Doc::Group(inner) => hard_flat_width(inner),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easy_flat_form() {
        let d = easy_call_three();
        // line() flattens to a single space; line_or_empty() flattens to "".
        assert_eq!(crate::render_flat(&d), "f(x, y, z,)");
    }

    #[test]
    fn medium_cat_empty() {
        let result = medium_cat(&[]);
        assert!(matches!(result, Doc::Nil));
    }

    #[test]
    fn medium_cat_three() {
        let parts = [text("a"), text("b"), text("c")];
        assert_eq!(crate::render_flat(&medium_cat(&parts)), "abc");
    }

    #[test]
    fn medium_intersperse_three() {
        let parts = [text("a"), text("b"), text("c")];
        assert_eq!(
            crate::render_flat(&medium_intersperse(text(", "), &parts)),
            "a, b, c"
        );
    }

    #[test]
    fn hard_flat_width_empty() {
        assert_eq!(hard_flat_width(&Doc::Nil), 0);
    }

    #[test]
    fn hard_flat_width_text() {
        assert_eq!(hard_flat_width(&text("hello")), 5);
    }

    #[test]
    fn hard_flat_width_let() {
        let d = crate::let_in("x", text("1"), text("x + 1"));
        assert_eq!(hard_flat_width(&d), "let x = 1 in x + 1".len());
    }
}
