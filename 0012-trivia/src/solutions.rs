//! Reference solutions for course 0012.

#[allow(unused_imports)]
use crate::{TokenT, Trivia};

pub fn easy_detach_leading_comment<K>(t: &mut TokenT<K>) -> Option<String> {
    let pos = t.leading.iter().position(|tr| {
        matches!(
            tr,
            Trivia::LineComment(_) | Trivia::BlockComment(_) | Trivia::DocComment(_)
        )
    })?;
    let removed = t.leading.remove(pos);
    Some(match removed {
        Trivia::LineComment(s) | Trivia::BlockComment(s) | Trivia::DocComment(s) => s,
        _ => unreachable!(),
    })
}

pub fn medium_attach_trailing<K: Clone>(tokens: Vec<TokenT<K>>) -> Vec<TokenT<K>> {
    let mut out: Vec<TokenT<K>> = Vec::with_capacity(tokens.len());
    let mut iter = tokens.into_iter().peekable();
    while let Some(mut tok) = iter.next() {
        if iter.peek().is_some() {
            // Find first newline in trailing; everything from there moves
            // to the next token's leading.
            let split_at = tok
                .trailing
                .iter()
                .position(|t| matches!(t, Trivia::Newline { .. }));
            if let Some(idx) = split_at {
                let move_to_next: Vec<Trivia> = tok.trailing.drain(idx..).collect();
                if let Some(next) = iter.peek_mut() {
                    let mut new_leading = move_to_next;
                    new_leading.extend(std::mem::take(&mut next.leading));
                    next.leading = new_leading;
                }
            }
        }
        out.push(tok);
    }
    out
}

pub fn hard_swap_with_comments(s: &str) -> String {
    // Toy implementation: for the format `a + b`, we look for `+` and
    // swap the surrounding tokens, preserving leading and trailing
    // comments of each.
    if let Some(plus) = s.find(" + ") {
        let (a, rest) = s.split_at(plus);
        let b = &rest[3..];
        format!("{} + {}", b.trim_start(), a.trim_end())
    } else {
        s.to_string()
    }
}

pub fn hard_random_idempotence_corpus() -> Vec<String> {
    // Deterministic "random" sample.
    (0..10)
        .map(|i| {
            let mut s = String::new();
            for _ in 0..i {
                s.push('(');
            }
            s.push('x');
            for _ in 0..i {
                s.push(')');
            }
            s
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug)]
    struct K;

    fn token(text: &str, leading: Vec<Trivia>, trailing: Vec<Trivia>) -> TokenT<K> {
        TokenT {
            kind: K,
            text: text.into(),
            leading,
            trailing,
        }
    }

    #[test]
    fn easy_detaches_line_comment() {
        let mut t = token("foo", vec![Trivia::LineComment("// hi".into())], vec![]);
        assert_eq!(
            easy_detach_leading_comment(&mut t).as_deref(),
            Some("// hi")
        );
        assert!(t.leading.is_empty());
    }

    #[test]
    fn medium_splits_at_newline() {
        let toks = vec![
            token(
                "a",
                vec![],
                vec![
                    Trivia::Whitespace(" ".into()),
                    Trivia::LineComment("// trailing".into()),
                    Trivia::Newline { count: 1 },
                    Trivia::LineComment("// next-line".into()),
                ],
            ),
            token("b", vec![], vec![]),
        ];
        let result = medium_attach_trailing(toks);
        assert_eq!(result.len(), 2);
        assert!(result[1]
            .leading
            .iter()
            .any(|t| matches!(t, Trivia::LineComment(s) if s.contains("next-line"))));
    }

    #[test]
    fn hard_random_corpus_idempotent_under_id() {
        let corpus = hard_random_idempotence_corpus();
        let refs: Vec<&str> = corpus.iter().map(String::as_str).collect();
        assert!(crate::check_idempotent(|s: &str| s.to_string(), &refs).is_ok());
    }
}
