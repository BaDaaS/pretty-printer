//! Reference solutions for course 0013.

#[allow(unused_imports)]
use crate::{Token, TokenKind, Trivia};

pub fn easy_line_col(source: &str, pos: usize) -> (usize, usize) {
    let mut line = 1usize;
    let mut col = 1usize;
    for (i, ch) in source.char_indices() {
        if i >= pos {
            break;
        }
        if ch == '\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
    }
    (line, col)
}

pub fn medium_float_regex() -> &'static str {
    // Standard float regex; same shape as ECMA / Rust.
    r"[0-9]+\.[0-9]+([eE][+-]?[0-9]+)?"
}

pub fn hard_maximal_munch_input() -> &'static str {
    // Without maximal munch a lexer might tokenise "==>" as ["=", "=>"]
    // (or "==", ">"); maximal munch produces ["==>"], which our lexer
    // does correctly via the i+2 lookahead.
    "==>"
}

pub fn hard_minimal_dfa_states_for_aabb() -> usize {
    // Standard textbook example (Aho/Sethi/Ullman, dragon book): the
    // minimal DFA for (a|b)*abb has 4 states.
    4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easy_line_col_first_char() {
        assert_eq!(easy_line_col("abc", 0), (1, 1));
    }

    #[test]
    fn easy_line_col_after_newline() {
        assert_eq!(easy_line_col("a\nb", 2), (2, 1));
    }

    #[test]
    fn medium_returns_some_regex() {
        assert!(medium_float_regex().contains("."));
    }

    #[test]
    fn hard_maximal_munch_lexes_fat_arrow() {
        let toks = crate::lex(hard_maximal_munch_input()).unwrap();
        assert_eq!(toks[0].kind, crate::TokenKind::FatArrow);
    }

    #[test]
    fn hard_dfa_has_four_states() {
        assert_eq!(hard_minimal_dfa_states_for_aabb(), 4);
    }
}
