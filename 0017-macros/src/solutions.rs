//! Reference solutions for course 0017.

#[allow(unused_imports)]
use crate::{macro_def_to_doc, MacroDef, Program};

pub fn easy_swap_macro() -> String {
    let m = MacroDef {
        name: "swap".into(),
        params: vec!["p".into()],
        body_source: "(snd p, fst p)".into(),
    };
    course_0006_lindig_2000::pretty(80, macro_def_to_doc(&m))
}

pub fn medium_alpha_rename(body: &str, from: &str, to: &str) -> String {
    // Naive whole-word substitution; a real implementation would walk
    // the AST to avoid renaming under shadowing binders.
    let mut out = String::with_capacity(body.len());
    let mut chars = body.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_ascii_alphabetic() || c == '_' {
            let mut word = String::new();
            word.push(c);
            while let Some(&n) = chars.peek() {
                if n.is_ascii_alphanumeric() || n == '_' {
                    word.push(n);
                    chars.next();
                } else {
                    break;
                }
            }
            if word == from {
                out.push_str(to);
            } else {
                out.push_str(&word);
            }
        } else {
            out.push(c);
        }
    }
    out
}

pub fn hard_expand(p: &Program, call: &str) -> String {
    // Toy: only handles "name(arg1, arg2)" with literal arguments and a
    // single-line body. Substitute parameters by arguments using
    // [`medium_alpha_rename`].
    let open = call.find('(').unwrap_or(call.len());
    let name = call[..open].trim().to_string();
    let args_str = call[open + 1..call.rfind(')').unwrap_or(call.len())].trim();
    let args: Vec<&str> = args_str.split(',').map(str::trim).collect();
    let Some(m) = p.macros.iter().find(|m| m.name == name) else {
        return call.to_string();
    };
    if m.params.len() != args.len() {
        return call.to_string();
    }
    let mut body = m.body_source.clone();
    for (param, arg) in m.params.iter().zip(args.iter()) {
        body = medium_alpha_rename(&body, param, arg);
    }
    body
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easy_renders_swap() {
        let s = easy_swap_macro();
        assert!(s.contains("macro swap"));
    }

    #[test]
    fn medium_renames_word() {
        assert_eq!(medium_alpha_rename("a + tmp", "tmp", "y"), "a + y");
        assert_eq!(medium_alpha_rename("tmp1 + tmp", "tmp", "y"), "tmp1 + y");
    }

    #[test]
    fn hard_expands_id() {
        let p = Program {
            macros: vec![MacroDef {
                name: "id".into(),
                params: vec!["x".into()],
                body_source: "x".into(),
            }],
            entry_source: "id(42)".into(),
        };
        assert_eq!(hard_expand(&p, "id(42)"), "42");
    }
}
