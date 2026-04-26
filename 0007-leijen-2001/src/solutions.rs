//! Reference solutions for course 0007.

#[allow(unused_imports)]
use crate::{
    align, concat, fill_sep, group, hardline, hsep, line, linebreak, nest, nil, softbreak,
    softline, text, vsep, Doc,
};

pub fn easy_parens(d: Doc) -> Doc {
    concat(text("("), concat(d, text(")")))
}
pub fn easy_brackets(d: Doc) -> Doc {
    concat(text("["), concat(d, text("]")))
}

pub fn medium_cat(xs: Vec<Doc>) -> Doc {
    if xs.is_empty() {
        return nil();
    }
    let mut iter = xs.into_iter();
    let mut acc = iter.next().unwrap();
    for d in iter {
        acc = concat(acc, concat(softbreak(), d));
    }
    group(acc)
}

pub use crate::exercises::Json;

pub fn medium_json(j: &Json) -> Doc {
    match j {
        Json::Null => text("null"),
        Json::Bool(true) => text("true"),
        Json::Bool(false) => text("false"),
        Json::Number(n) => text(format!("{}", n)),
        Json::String(s) => text(format!("\"{}\"", s)),
        Json::Array(items) => {
            if items.is_empty() {
                return text("[]");
            }
            let body = items
                .iter()
                .map(medium_json)
                .reduce(|a, b| concat(a, concat(text(","), concat(line(), b))))
                .unwrap();
            group(concat(
                text("["),
                concat(
                    nest(2, concat(linebreak(), body)),
                    concat(linebreak(), text("]")),
                ),
            ))
        }
        Json::Object(entries) => {
            if entries.is_empty() {
                return text("{}");
            }
            let body = entries
                .iter()
                .map(|(k, v)| {
                    concat(
                        text(format!("\"{}\":", k)),
                        concat(text(" "), medium_json(v)),
                    )
                })
                .reduce(|a, b| concat(a, concat(text(","), concat(line(), b))))
                .unwrap();
            group(concat(
                text("{"),
                concat(
                    nest(2, concat(linebreak(), body)),
                    concat(linebreak(), text("}")),
                ),
            ))
        }
    }
}

pub fn hard_max_worklist_depth(d: &Doc) -> usize {
    // Worst case: every Concat pushes two entries; depth is bounded by the
    // height of the tree of Concat nodes. For a left-heavy tree of depth n
    // the max depth is approximately n.
    fn h(d: &Doc) -> usize {
        match d {
            Doc::Nil | Doc::Text(_) | Doc::Line { .. } | Doc::HardLine => 1,
            Doc::Concat(a, b) => 1 + h(a).max(h(b)),
            Doc::Nest(_, inner) | Doc::Group(inner) | Doc::Align(inner) => 1 + h(inner),
        }
    }
    h(d)
}

pub fn hard_pretty_into(width: usize, d: Doc, buf: &mut String) {
    buf.push_str(&crate::pretty(width, d));
}

pub use crate::exercises::Tree;

pub fn hard_lisp_tree(t: &Tree) -> Doc {
    if t.children.is_empty() {
        return text(t.label.clone());
    }
    let head = text(t.label.clone());
    let kids = t
        .children
        .iter()
        .map(hard_lisp_tree)
        .reduce(|a, b| concat(a, concat(line(), b)))
        .unwrap();
    group(concat(
        text("("),
        concat(head, concat(nest(2, concat(line(), kids)), text(")"))),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easy_parens_works() {
        assert_eq!(crate::pretty(80, easy_parens(text("a"))), "(a)");
    }

    #[test]
    fn medium_json_array_flat() {
        let j = Json::Array(vec![Json::Number(1.0), Json::Number(2.0)]);
        assert_eq!(crate::pretty(80, medium_json(&j)), "[1, 2]");
    }

    #[test]
    fn medium_json_object_breaks() {
        let j = Json::Object(vec![
            ("name".into(), Json::String("daniel".into())),
            ("age".into(), Json::Number(33.0)),
        ]);
        let s = crate::pretty(8, medium_json(&j));
        assert!(s.contains('\n'));
    }

    #[test]
    fn hard_lisp_renders() {
        let t = Tree {
            label: "f".into(),
            children: vec![
                Tree {
                    label: "x".into(),
                    children: vec![],
                },
                Tree {
                    label: "y".into(),
                    children: vec![],
                },
            ],
        };
        assert_eq!(crate::pretty(80, hard_lisp_tree(&t)), "(f x y)");
    }
}
