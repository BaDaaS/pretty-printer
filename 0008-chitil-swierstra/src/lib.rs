//! Course 0008 - Chitil 2005 / Swierstra and Chitil 2009.
//!
//! References:
//! - Olaf Chitil, *Pretty printing with lazy dequeues*, ACM TOPLAS 27(1),
//!   163 to 184, 2005.
//!   <https://www.cs.kent.ac.uk/people/staff/oc/papers/PrettyPrintingTOPLAS.pdf>
//! - S. Doaitse Swierstra and Olaf Chitil, *Linear, bounded, functional
//!   pretty-printing*, Journal of Functional Programming 19(1), 1 to 16,
//!   2009.
//!   <https://www.cs.uu.nl/research/techreps/repo/CS-2004/2004-025a.pdf>
//!
//! These two papers reduce Wadler/Lindig's `O(n + n*w)` to genuinely
//! `O(n)` time and `O(w)` space using a *delay queue* of pending tokens.
//! The structure is essentially Oppen's idea applied to the algebraic IR,
//! recovered functionally rather than imperatively.
//!
//! For brevity we present a simplified version that captures the
//! algorithmic essence: a streaming front-end that emits "horizontal" or
//! "newline" decisions on the fly, with a bounded look-ahead window.

pub mod exercises;
pub mod solutions;

use std::collections::VecDeque;

// #anchor: cs_token
/// A "linearised" pretty-printing token. The IR has already been walked
/// once (in O(n)) and converted to this stream. The streaming back-end
/// then runs in O(w) memory.
#[derive(Debug, Clone)]
pub enum Tok {
    Text(String),
    /// Soft break: counts as `flat_width` columns when fitting; becomes a
    /// real newline at the current indent when broken.
    Soft {
        flat_width: usize,
    },
    /// Hard newline.
    Hard,
    /// Open a group at indent `i` (relative to the surrounding context).
    Open {
        indent: i32,
    },
    /// Close the most recently opened group.
    Close,
}
// #end

// #anchor: cs_streaming
/// The bounded-memory streaming printer. We buffer tokens only while at
/// least one group is *undecided*; tokens at depth zero stream out
/// immediately.
///
/// Two invariants guide the design:
///
/// 1. While `depth == 0`, the queue is empty (everything streams out).
/// 2. While `depth > 0`, the queue contains exactly the tokens emitted
///    since the outermost still-open group. Its flat width is bounded
///    by `width - col_at_outermost_open` because as soon as the bound
///    is exceeded we commit the outermost group to broken.
pub struct StreamPrinter {
    width: i32,
    out: String,
    col: i32,
    /// Queue starts at the outermost unsettled `Open` and contains
    /// every token since.
    queue: VecDeque<Tok>,
    /// Flat width of the queue.
    queued_width: i32,
    /// Indent stack: pushed on `Open` *emit*, popped on `Close` emit.
    indents: Vec<i32>,
    /// Currently nested undecided groups (`depth = open_offsets.len()`).
    open_offsets: Vec<i32>,
    /// `col` at the moment the outermost queued `Open` was pushed; used
    /// to decide if the queued group fits.
    col_at_outer_open: i32,
}

impl StreamPrinter {
    pub fn new(width: i32) -> Self {
        Self {
            width,
            out: String::new(),
            col: 0,
            queue: VecDeque::new(),
            queued_width: 0,
            indents: Vec::new(),
            open_offsets: Vec::new(),
            col_at_outer_open: 0,
        }
    }

    pub fn finish(mut self) -> String {
        // Whatever is still queued at end-of-stream gets emitted as is.
        while let Some(tok) = self.queue.pop_front() {
            self.emit_decided(tok);
        }
        self.out
    }

    pub fn push(&mut self, tok: Tok) {
        if self.open_offsets.is_empty() && !matches!(tok, Tok::Open { .. }) {
            // depth zero: stream out.
            self.emit_decided(tok);
            return;
        }
        match &tok {
            Tok::Text(s) => self.queued_width += s.chars().count() as i32,
            Tok::Soft { flat_width } => self.queued_width += *flat_width as i32,
            Tok::Hard | Tok::Open { .. } | Tok::Close => {}
        }
        match &tok {
            Tok::Open { indent } => {
                if self.open_offsets.is_empty() {
                    self.col_at_outer_open = self.col;
                }
                self.open_offsets.push(*indent);
            }
            Tok::Close => {
                self.open_offsets.pop();
            }
            _ => {}
        }
        self.queue.push_back(tok);

        // If the queued group has overflowed, commit the outermost one to
        // broken: replace its in-scope `Soft`s with `Hard`s.
        if self.col_at_outer_open + self.queued_width > self.width {
            self.break_outer_group();
        }

        // If depth reached zero (the outermost was just closed) we can
        // safely flush everything queued.
        if self.open_offsets.is_empty() {
            while let Some(t) = self.queue.pop_front() {
                self.emit_decided(t);
            }
            self.queued_width = 0;
        }
    }

    /// Walk the queue from the front, find the matching `Close` of the
    /// outermost `Open`, and rewrite each `Soft` in its scope to `Hard`.
    /// (A real implementation chooses consistent vs inconsistent here.)
    fn break_outer_group(&mut self) {
        let mut depth = 0i32;
        for j in 0..self.queue.len() {
            match &self.queue[j] {
                Tok::Open { .. } => depth += 1,
                Tok::Close => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                Tok::Soft { flat_width } => {
                    if depth >= 1 {
                        self.queued_width -= *flat_width as i32;
                        self.queue[j] = Tok::Hard;
                    }
                }
                _ => {}
            }
        }
    }

    fn emit_decided(&mut self, tok: Tok) {
        match tok {
            Tok::Text(s) => {
                self.out.push_str(&s);
                self.col += s.chars().count() as i32;
            }
            Tok::Soft { flat_width } => {
                for _ in 0..flat_width {
                    self.out.push(' ');
                }
                self.col += flat_width as i32;
            }
            Tok::Hard => {
                self.out.push('\n');
                let indent = *self.indents.last().unwrap_or(&0);
                for _ in 0..indent {
                    self.out.push(' ');
                }
                self.col = indent;
            }
            Tok::Open { indent } => {
                let parent = *self.indents.last().unwrap_or(&0);
                self.indents.push(parent + indent);
            }
            Tok::Close => {
                self.indents.pop();
            }
        }
    }
}
// #end

// #anchor: cs_demo
pub fn print_args(args: &[&str], width: i32) -> String {
    let mut p = StreamPrinter::new(width);
    p.push(Tok::Text("call(".into()));
    p.push(Tok::Open { indent: 4 });
    for (i, a) in args.iter().enumerate() {
        if i > 0 {
            p.push(Tok::Text(",".into()));
            p.push(Tok::Soft { flat_width: 1 });
        }
        p.push(Tok::Text((*a).into()));
    }
    p.push(Tok::Close);
    p.push(Tok::Text(")".into()));
    p.finish()
}
// #end

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_when_fits() {
        assert_eq!(print_args(&["1", "2", "3"], 80), "call(1, 2, 3)");
    }

    #[test]
    fn breaks_when_too_wide() {
        let s = print_args(&["aaaa", "bbbb", "cccc", "dddd"], 12);
        assert!(s.contains('\n'));
    }
}
