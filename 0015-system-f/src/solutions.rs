//! Reference solutions for course 0015.

#[allow(unused_imports)]
use course_0014_parser::{parse, Expr};

pub fn easy_curry_newlines() -> usize {
    let s = crate::format("\\x. \\y. \\z. x y z", 8).unwrap();
    s.matches('\n').count()
}

pub fn medium_roundtrip(corpus: &[&str], width: usize) -> Result<(), String> {
    for input in corpus {
        let original = parse(input).map_err(|e| format!("parse {:?}: {}", input, e))?;
        let formatted = crate::format(input, width)?;
        let parsed_again =
            parse(&formatted).map_err(|e| format!("re-parse {:?}: {}", formatted, e))?;
        if original != parsed_again {
            return Err(format!(
                "AST changed on {:?}\n  before = {:?}\n  after  = {:?}",
                input, original, parsed_again
            ));
        }
    }
    Ok(())
}

pub fn hard_church_not(width: usize) -> String {
    let src = "\\b : forall A. A -> A -> A. \\\\A. \\t : A. \\f : A. b [A] f t";
    crate::format(src, width).unwrap_or_default()
}

pub fn hard_let_in_let_example(width: usize) -> (String, String) {
    let input = "let x = 1 in let y = 2 in y";
    let output = crate::format(input, width).unwrap_or_default();
    (input.to_string(), output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easy_returns_some() {
        let _ = easy_curry_newlines();
    }

    #[test]
    fn medium_roundtrip_short_corpus() {
        let corpus = ["1", "x", "f x", "\\x. x"];
        assert!(medium_roundtrip(&corpus, 80).is_ok());
    }

    #[test]
    fn hard_church_runs() {
        let s = hard_church_not(40);
        assert!(!s.is_empty());
    }
}
