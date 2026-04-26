//! Course 0003 - Oppen 1980: streaming pretty-printer in O(n) time, O(w)
//! space.
//!
//! Reference: Derek C. Oppen, *Pretty Printing*, ACM TOPLAS 2(4), 465 to 483
//! (October 1980). https://doi.org/10.1145/357114.357115
//!
//! The algorithm consumes a *stream* of pretty-printing instructions and
//! produces a stream of formatted characters, never holding more than O(w)
//! tokens in memory where `w` is the page width.

pub mod exercises;
pub mod solutions;

use std::collections::VecDeque;

// #anchor: oppen_token
/// The token alphabet of Oppen's algorithm.
///
/// `BeginConsistent` ("inconsistent" in the paper, but the modern naming
/// favours "consistent" for the variant where *either all* breaks render as
/// newlines *or none do*) corresponds to a [`Doc::Group`]. `BeginInconsistent`
/// is a variant where each [`Break`] is decided independently.
#[derive(Debug, Clone)]
pub enum Token {
    /// A literal string. Cannot contain newlines.
    String(String),
    /// A potential break point. `blank` = number of spaces if it stays flat;
    /// `offset` = additional indent applied to subsequent lines if it breaks.
    Break { blank: usize, offset: i32 },
    /// Open a *consistent* group: either all `Break`s in this group break
    /// (vertical layout) or none do (horizontal).
    BeginConsistent { offset: i32 },
    /// Open an *inconsistent* group: each `Break` decides independently
    /// whether to break.
    BeginInconsistent { offset: i32 },
    /// Close the most recently opened group.
    End,
}
// #end

// #anchor: oppen_break_type
/// Once a group is being printed (in the second pass), we have committed to
/// either `Fits` (everything on one line) or `Broken` (every `Break` is a
/// real newline) for its consistent variant; or to a per-break decision for
/// its inconsistent variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PrintMode {
    Fits,
    Broken,
    /// Per-break decision (inconsistent group).
    Auto,
}
// #end

// #anchor: oppen_printer
/// The streaming pretty-printer.
///
/// To keep `scan_stack` indices stable in the face of buffer flushes we use
/// *absolute* indices into a [`VecDeque`] paired with a `base` offset; the
/// live window is `buf[idx - base]`. The paper uses a true circular buffer,
/// which is asymptotically equivalent.
pub struct Printer {
    margin: i32,
    out: String,
    space: i32,
    /// Buffered tokens whose layout is not yet decided.
    buf: VecDeque<(Token, i32)>,
    /// Absolute index of `buf[0]` (i.e. the count of tokens already popped).
    base: usize,
    right_total: i32,
    left_total: i32,
    /// Absolute indices of pending BEGIN/BREAK tokens awaiting size info.
    scan_stack: VecDeque<usize>,
    /// Print stack: when we begin a group we push (indent, mode); we pop at
    /// END.
    print_stack: Vec<(i32, PrintMode)>,
}

impl Printer {
    pub fn new(margin: i32) -> Self {
        Self {
            margin,
            out: String::new(),
            space: margin,
            buf: VecDeque::new(),
            base: 0,
            right_total: 0,
            left_total: 0,
            scan_stack: VecDeque::new(),
            print_stack: Vec::new(),
        }
    }

    pub fn finish(mut self) -> String {
        self.flush_all();
        self.out
    }

    fn at(&self, abs: usize) -> &(Token, i32) {
        &self.buf[abs - self.base]
    }
    fn at_mut(&mut self, abs: usize) -> &mut (Token, i32) {
        let i = abs - self.base;
        &mut self.buf[i]
    }
    fn next_abs(&self) -> usize {
        self.base + self.buf.len()
    }

    fn flush_all(&mut self) {
        while let Some((tok, size)) = self.buf.pop_front() {
            self.base += 1;
            self.print(&tok, size);
        }
    }

    /// Push a token through the scanner.
    pub fn scan(&mut self, tok: Token) {
        match &tok {
            Token::String(s) => {
                let len = s.chars().count() as i32;
                if self.scan_stack.is_empty() {
                    self.print(&tok, len);
                } else {
                    self.right_total += len;
                    self.buf.push_back((tok, len));
                    self.check_stream();
                }
            }
            Token::Break { blank, .. } => {
                let blank = *blank as i32;
                if self.scan_stack.is_empty() {
                    self.left_total = 1;
                    self.right_total = 1;
                    self.buf.clear();
                    self.base = self.next_abs();
                }
                if let Some(&top) = self.scan_stack.back() {
                    if matches!(self.at(top).0, Token::Break { .. }) {
                        self.scan_stack.pop_back();
                        let new_size = self.right_total + self.at(top).1;
                        self.at_mut(top).1 = new_size;
                    }
                }
                let idx = self.next_abs();
                self.buf.push_back((tok, -self.right_total));
                self.scan_stack.push_back(idx);
                self.right_total += blank;
            }
            Token::BeginConsistent { .. } | Token::BeginInconsistent { .. } => {
                if self.scan_stack.is_empty() {
                    self.left_total = 1;
                    self.right_total = 1;
                    self.buf.clear();
                    self.base = self.next_abs();
                }
                let idx = self.next_abs();
                self.buf.push_back((tok, -self.right_total));
                self.scan_stack.push_back(idx);
            }
            Token::End => {
                if self.scan_stack.is_empty() {
                    self.print(&tok, 0);
                } else {
                    self.buf.push_back((tok, -1));
                    if let Some(top) = self.scan_stack.pop_back() {
                        let new_size = self.right_total + self.at(top).1;
                        self.at_mut(top).1 = new_size;
                        if matches!(self.at(top).0, Token::Break { .. }) {
                            if let Some(top2) = self.scan_stack.pop_back() {
                                let new_size2 = self.right_total + self.at(top2).1;
                                self.at_mut(top2).1 = new_size2;
                            }
                        }
                    }
                    if self.scan_stack.is_empty() {
                        self.flush_all();
                    }
                }
            }
        }
    }

    /// Force buffered tokens to print whenever the buffered width exceeds the
    /// remaining page width. This is what bounds the buffer to O(w).
    fn check_stream(&mut self) {
        while self.right_total - self.left_total > self.space {
            if let Some(bottom) = self.scan_stack.pop_front() {
                self.at_mut(bottom).1 = i32::MAX;
            } else {
                break;
            }
            self.advance_left();
            if self.buf.is_empty() {
                break;
            }
        }
    }

    fn advance_left(&mut self) {
        while let Some(&(_, size)) = self.buf.front() {
            if size < 0 {
                break;
            }
            let (tok, size) = self.buf.pop_front().unwrap();
            self.base += 1;
            let advance = match &tok {
                Token::String(s) => s.chars().count() as i32,
                Token::Break { blank, .. } => *blank as i32,
                _ => 0,
            };
            self.left_total += advance;
            self.print(&tok, size);
        }
    }

    /// Print a single token (the second "pass").
    fn print(&mut self, tok: &Token, size: i32) {
        match tok {
            Token::String(s) => {
                self.out.push_str(s);
                self.space -= s.chars().count() as i32;
            }
            Token::BeginConsistent { offset } => {
                let mode = if size > self.space {
                    PrintMode::Broken
                } else {
                    PrintMode::Fits
                };
                self.print_stack.push((self.space + offset, mode));
            }
            Token::BeginInconsistent { offset } => {
                let mode = if size > self.space {
                    PrintMode::Auto
                } else {
                    PrintMode::Fits
                };
                self.print_stack.push((self.space + offset, mode));
            }
            Token::End => {
                self.print_stack.pop();
            }
            Token::Break { blank, offset } => {
                let blank = *blank as i32;
                let &(group_space, mode) = self
                    .print_stack
                    .last()
                    .unwrap_or(&(self.margin, PrintMode::Fits));
                let break_now = match mode {
                    PrintMode::Broken => true,
                    PrintMode::Fits => false,
                    PrintMode::Auto => size > self.space,
                };
                if break_now {
                    let new_indent = (self.margin - group_space + offset).max(0);
                    self.out.push('\n');
                    for _ in 0..new_indent {
                        self.out.push(' ');
                    }
                    self.space = self.margin - new_indent;
                } else {
                    for _ in 0..blank {
                        self.out.push(' ');
                    }
                    self.space -= blank;
                }
            }
        }
    }
}
// #end

// #anchor: oppen_demo
/// A small driver: `[1, 2, 3, ..., n]` printed with consistent break
/// behaviour.
pub fn print_list(items: &[i32], width: i32) -> String {
    let mut p = Printer::new(width);
    p.scan(Token::String("[".into()));
    p.scan(Token::BeginConsistent { offset: 1 });
    for (i, n) in items.iter().enumerate() {
        if i > 0 {
            p.scan(Token::String(",".into()));
            p.scan(Token::Break {
                blank: 1,
                offset: 0,
            });
        }
        p.scan(Token::String(n.to_string()));
    }
    p.scan(Token::End);
    p.scan(Token::String("]".into()));
    p.finish()
}
// #end

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fits_on_one_line() {
        assert_eq!(print_list(&[1, 2, 3], 80), "[1, 2, 3]");
    }

    #[test]
    fn breaks_when_too_wide() {
        let s = print_list(&[100, 200, 300, 400, 500, 600, 700, 800], 20);
        assert!(s.contains('\n'), "expected newline in {:?}", s);
    }

    #[test]
    fn empty_list() {
        assert_eq!(print_list(&[], 80), "[]");
    }
}
