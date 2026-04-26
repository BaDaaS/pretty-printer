//! Reference solutions for course 0000.

pub fn easy_central_data_structure_name() -> &'static str {
    "Doc"
}

pub fn medium_max_line_width(s: &str) -> usize {
    s.split('\n').map(str::len).max().unwrap_or(0)
}

pub fn hard_check_idempotent<F>(f: F, corpus: &[&str]) -> Result<(), String>
where
    F: Fn(&str) -> String,
{
    for input in corpus {
        let once = f(input);
        let twice = f(&once);
        if once != twice {
            return Err(format!(
                "not idempotent on input {:?}\n  first  = {:?}\n  second = {:?}",
                input, once, twice
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easy_returns_doc() {
        assert_eq!(easy_central_data_structure_name(), "Doc");
    }

    #[test]
    fn medium_handles_empty() {
        assert_eq!(medium_max_line_width(""), 0);
    }

    #[test]
    fn medium_handles_single() {
        assert_eq!(medium_max_line_width("hello"), 5);
    }

    #[test]
    fn medium_picks_longest() {
        assert_eq!(medium_max_line_width("a\nbbb\ncc"), 3);
    }

    #[test]
    fn hard_idempotent_identity() {
        let id = |s: &str| s.to_string();
        assert!(hard_check_idempotent(id, &["foo", "bar"]).is_ok());
    }

    #[test]
    fn hard_idempotent_double_quote() {
        let f = |s: &str| format!("\"{}\"", s);
        let result = hard_check_idempotent(f, &["x"]);
        assert!(result.is_err());
    }
}
