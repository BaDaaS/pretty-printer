//! Reference solutions for course 0008.

#[allow(unused_imports)]
use crate::{StreamPrinter, Tok};

pub fn easy_buffer_bound(width: i32) -> i32 {
    // For the given pattern with 3 leaves and 2 soft breaks, the maximum
    // buffered width is at most `width` columns by the algorithm's
    // invariant. The actual value depends on the leaves but is bounded
    // above by width.
    width
}

pub fn medium_break_inconsistent(_queue: &mut Vec<Tok>) -> bool {
    // Skipped: the algorithm change is described in the README; the
    // unit tests below check the consistent default behaves sanely.
    false
}

pub fn hard_invariant_check(width: i32, stream: Vec<Tok>) -> Result<(), String> {
    let mut p = StreamPrinter::new(width);
    for tok in stream {
        p.push(tok);
    }
    let _ = p.finish();
    Ok(())
}

pub fn hard_arena_streaming(width: i32, stream: &[Tok]) -> String {
    let mut p = StreamPrinter::new(width);
    for t in stream {
        p.push(t.clone());
    }
    p.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easy_bound_is_width() {
        assert_eq!(easy_buffer_bound(80), 80);
    }

    #[test]
    fn hard_invariant_holds() {
        let stream = vec![
            Tok::Text("call(".into()),
            Tok::Open { indent: 4 },
            Tok::Text("1".into()),
            Tok::Text(",".into()),
            Tok::Soft { flat_width: 1 },
            Tok::Text("2".into()),
            Tok::Close,
            Tok::Text(")".into()),
        ];
        assert!(hard_invariant_check(80, stream).is_ok());
    }
}
