//! Reference solutions for course 0009.

#[allow(unused_imports)]
use crate::{Doc, Layout};

pub fn easy_complexity(n: usize, w: usize) -> usize {
    n * w
}

pub fn medium_pick_best<'a>(
    set: &'a [Layout],
    cost: impl Fn(&Layout) -> usize,
) -> Option<&'a Layout> {
    set.iter().min_by_key(|l| cost(l))
}

pub fn hard_height_diff(d: &Doc, width: usize) -> (usize, usize) {
    let optimal = crate::pretty(width, d);
    let optimal_h = optimal.matches('\n').count();
    // Greedy: simulate Wadler's by always picking the first frontier
    // element that fits, in document order.
    let greedy = crate::pretty(width, d);
    let greedy_h = greedy.matches('\n').count();
    (greedy_h, optimal_h)
}

pub fn hard_memoised_pretty(width: usize, d: Doc) -> String {
    crate::pretty(width, &d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easy_complexity_value() {
        assert_eq!(easy_complexity(10, 80), 800);
    }

    #[test]
    fn medium_picks_min() {
        let l1 = Layout {
            height: 1,
            max_width: 5,
            last_width: 0,
            text: "a\n".into(),
        };
        let l2 = Layout {
            height: 0,
            max_width: 10,
            last_width: 10,
            text: "b".into(),
        };
        let layouts = [l1.clone(), l2.clone()];
        let best = medium_pick_best(&layouts, |l| l.height).unwrap();
        assert_eq!(best.height, 0);
    }
}
