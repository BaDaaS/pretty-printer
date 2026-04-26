//! Reference solutions for course 0003.

use crate::{Printer, Token};

pub fn easy_if_then_else(c: &str, t: &str, e: &str, width: i32) -> String {
    let mut p = Printer::new(width);
    p.scan(Token::BeginConsistent { offset: 0 });
    p.scan(Token::String(format!("if {}", c)));
    p.scan(Token::Break {
        blank: 1,
        offset: 0,
    });
    p.scan(Token::String(format!("then {}", t)));
    p.scan(Token::Break {
        blank: 1,
        offset: 0,
    });
    p.scan(Token::String(format!("else {}", e)));
    p.scan(Token::End);
    p.finish()
}

pub fn medium_call_inconsistent(f: &str, args: &[&str], width: i32) -> String {
    let mut p = Printer::new(width);
    p.scan(Token::String(format!("{}(", f)));
    p.scan(Token::BeginInconsistent { offset: 0 });
    for (i, a) in args.iter().enumerate() {
        if i > 0 {
            p.scan(Token::String(",".into()));
            p.scan(Token::Break {
                blank: 1,
                offset: 0,
            });
        }
        p.scan(Token::String((*a).into()));
    }
    p.scan(Token::End);
    p.scan(Token::String(")".into()));
    p.finish()
}

pub fn hard_block(stmts: &[&str], width: i32) -> String {
    let mut p = Printer::new(width);
    p.scan(Token::String("{".into()));
    p.scan(Token::BeginConsistent { offset: 2 });
    for (i, s) in stmts.iter().enumerate() {
        p.scan(Token::Break {
            blank: 1,
            offset: 0,
        });
        p.scan(Token::String((*s).into()));
        if i + 1 < stmts.len() {
            p.scan(Token::String(";".into()));
        }
    }
    p.scan(Token::End);
    p.scan(Token::Break {
        blank: 1,
        offset: -2,
    });
    p.scan(Token::String("}".into()));
    p.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easy_flat() {
        let s = easy_if_then_else("c", "t", "e", 80);
        assert_eq!(s, "if c then t else e");
    }

    #[test]
    fn easy_broken() {
        let s = easy_if_then_else("c", "t", "e", 5);
        assert!(s.contains('\n'));
    }

    #[test]
    fn medium_flat() {
        let s = medium_call_inconsistent("f", &["1", "2", "3"], 80);
        assert_eq!(s, "f(1, 2, 3)");
    }

    #[test]
    fn medium_broken() {
        let s = medium_call_inconsistent("f", &["aaaa", "bbbb", "cccc", "dddd", "eeee"], 12);
        assert!(s.contains('\n'));
    }

    #[test]
    fn hard_flat() {
        let s = hard_block(&["a", "b", "c"], 80);
        assert!(s.starts_with('{'));
        assert!(s.ends_with('}'));
        assert!(!s.contains('\n'));
    }

    #[test]
    fn hard_broken() {
        let s = hard_block(&["statement_a", "statement_b", "statement_c"], 20);
        assert!(s.contains('\n'));
    }
}
