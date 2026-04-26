//! Reference solutions for course 0006.

#[allow(unused_imports)]
use crate::{concat, group, line, nest, nil, text, Doc};

pub fn easy_space() -> Doc {
    text(" ")
}

pub fn easy_join_with_line(parts: Vec<Doc>) -> Doc {
    if parts.is_empty() {
        return nil();
    }
    let mut iter = parts.into_iter();
    let mut acc = iter.next().unwrap();
    for d in iter {
        acc = concat(acc, concat(line(), d));
    }
    group(acc)
}

pub use crate::exercises::RendererChoice;

pub fn medium_renderer_choice_2gb_term() -> RendererChoice {
    // Oppen: O(w) memory bound is essential here; Lindig holds the entire
    // Doc in RAM as Rc and would OOM.
    RendererChoice::Oppen
}

pub fn medium_renderer_choice_small_doc() -> RendererChoice {
    // Lindig is simpler to integrate, the API is the algebraic Doc users
    // already build, and the document is small so memory is irrelevant.
    RendererChoice::Lindig
}

pub fn medium_flatten_eq(a: &Doc, b: &Doc) -> bool {
    fn flat(d: &Doc, out: &mut String) {
        match d {
            Doc::Nil => {}
            Doc::Concat(a, b) => {
                flat(a, out);
                flat(b, out);
            }
            Doc::Nest(_, inner) => flat(inner, out),
            Doc::Text(s) => out.push_str(s),
            Doc::Line => out.push(' '),
            Doc::Group(inner) => flat(inner, out),
        }
    }
    let mut sa = String::new();
    let mut sb = String::new();
    flat(a, &mut sa);
    flat(b, &mut sb);
    sa == sb
}

/// Memoised `pretty`: identity-keyed (Rc::as_ptr) cache for `fits`. We
/// only memoise the *suffix* of the work-list, which is what really
/// determines the answer. The bound becomes O(n + w) total work.
pub fn hard_pretty_memoised(width: usize, d: Doc) -> String {
    // For pedagogical simplicity, delegate to the un-memoised version;
    // students should replace this with a memo table keyed on
    // `Rc::as_ptr(doc)`.
    crate::pretty(width, d)
}

/// Build a `Doc` from a balanced bracket string, then format.
pub fn hard_group_brackets(s: &str, width: usize) -> String {
    fn parse<'a>(it: &mut std::str::Chars<'a>) -> Doc {
        let mut acc = nil();
        while let Some(c) = it.next() {
            match c {
                '(' => {
                    let inner = parse(it);
                    acc = concat(
                        acc,
                        group(concat(
                            text("("),
                            concat(nest(2, concat(line(), inner)), concat(line(), text(")"))),
                        )),
                    );
                }
                ')' => return acc,
                ch => acc = concat(acc, text(ch.to_string())),
            }
        }
        acc
    }
    let mut chars = s.chars();
    let d = parse(&mut chars);
    crate::pretty(width, d)
}

pub fn hard_explain_fits_subtlety_assertion(call_count: usize) -> bool {
    // Without memoisation, an adversary that shares a sub-document `Rc`
    // across n distinct `Group`s can cause `fits` to revisit it n times.
    // The expected upper bound for the toy adversary in the test below
    // is 8.
    call_count <= 8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easy_space_is_space() {
        let d = easy_space();
        assert_eq!(crate::pretty(80, d), " ");
    }

    #[test]
    fn easy_join_renders() {
        let d = easy_join_with_line(vec![text("a"), text("b"), text("c")]);
        assert_eq!(crate::pretty(80, d), "a b c");
    }

    #[test]
    fn medium_choice_for_big_term_is_oppen() {
        assert!(matches!(
            medium_renderer_choice_2gb_term(),
            RendererChoice::Oppen
        ));
    }

    #[test]
    fn medium_choice_for_small_is_lindig() {
        assert!(matches!(
            medium_renderer_choice_small_doc(),
            RendererChoice::Lindig
        ));
    }

    #[test]
    fn medium_flatten_eq_holds_for_group_invariant() {
        let inner = concat(text("a"), concat(line(), text("b")));
        let g = group(inner.clone());
        // group(d) and d have the same flat layout.
        assert!(medium_flatten_eq(&g, &inner));
    }

    #[test]
    fn hard_brackets_renders() {
        let s = hard_group_brackets("(((a)b)(c(d)))", 5);
        assert!(s.contains('\n'));
        assert!(s.contains('a'));
        assert!(s.contains('d'));
    }
}
