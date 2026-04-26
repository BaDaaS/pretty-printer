# 0003 - Oppen 1980

## Goal

Implement Derek Oppen's foundational pretty-printer: a *streaming* algorithm
that reads a token stream and produces formatted output in linear time and
*constant* memory in the page width. This is the algorithm used by GHC's
`pretty` library, the OCaml `Format` module, and the Lean 4 pretty-printer.

## The setting

Oppen does not use a tree-shaped intermediate; he uses a *token stream*.
The producer (a tree-walking caller) emits tokens one at a time:

```rust fromFile:src/lib.rs#oppen_token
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
```

The token stream forms an implicit tree by matching `BeginConsistent` /
`BeginInconsistent` with `End`. Compared to our `Doc` IR from course 0002:

| Doc                | Oppen tokens                                       |
| ------------------ | -------------------------------------------------- |
| `text(s)`          | `String(s)`                                        |
| `line()`           | `Break { blank: 1, offset: 0 }`                    |
| `nest(k, group(d))` | `BeginConsistent { offset: k }`, ..., `End`        |
| inconsistent group | `BeginInconsistent { offset: k }`, ..., `End`      |

The difference between consistent and inconsistent groups is one of the
core design contributions of the paper. A consistent group is "all-or-
nothing": either every `Break` inside it produces a real newline, or none
do. An inconsistent group decides per-break.

For our final System F formatter (course 0015) we will mostly use
inconsistent groups for argument lists and consistent groups for top-level
control flow.

## The algorithm

Oppen's insight is that a printer can run in O(n) time and O(w) space if it:

1. Reads tokens from the producer one at a time.
2. Buffers tokens whose layout cannot yet be decided.
3. Computes the *size* of each block lazily by scanning forward.
4. Once the buffer's *width* exceeds the page width, force the oldest open
   block to broken so that we can flush.

To accomplish this, the algorithm maintains:

- A token buffer (FIFO, length bounded by O(w)).
- A `scan_stack` of indices into the buffer where the size is still being
  computed (active `BeginXxx` and `Break` tokens).
- A `print_stack` used by the print pass to remember the indent and mode of
  each currently-open group.
- Two integers `left_total` and `right_total` measuring the total widths of
  all printed and all scanned tokens respectively.

The bound `right_total - left_total <= margin` guarantees that whenever the
buffer would grow beyond the page width, we resolve it.

```rust fromFile:src/lib.rs#oppen_break_type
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
```

```rust fromFile:src/lib.rs#oppen_printer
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
```

The structure follows the original PASCAL closely. The two main entry
points are `scan` (called by the producer for each token) and `finish`
(called once at the end to flush the buffer).

## Why O(n) time and O(w) space

**Time.** Each token is `scan`-ed once and `print`-ed once. Both operations
do constant work plus a few stack pushes/pops; the amortised cost per token
is O(1). The only non-trivial loop is `check_stream`, which flushes from
the buffer; but every iteration removes one item from the buffer, so the
total number of iterations across the entire run is O(n).

**Space.** Whenever `right_total - left_total > margin`, `check_stream`
forces resolution of the oldest pending block, and the buffer shrinks. The
buffer therefore never holds more tokens than fit in a single line of width
`margin`. Each entry is constant size, so the total space is O(margin).

This is the reason Oppen's algorithm is the default in compilers and IDEs:
the printer uses O(w) memory regardless of program size. (Wadler's algorithm
of course 0005 holds the entire `Doc` in memory; Lindig's of course 0006
does too unless additional engineering is added; Bernardy's of course 0009
holds even more.)

## A worked driver

```rust fromFile:src/lib.rs#oppen_demo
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
```

`print_list(&[1, 2, 3], 80)` returns `[1, 2, 3]`; with a narrow margin it
returns

```text
[1,
 2,
 3]
```

(The `BeginConsistent { offset: 1 }` causes subsequent broken lines to be
indented one column past the `[`.)

## Connection to real-world formatters

- **OCaml `Format`** (`stdlib/format.ml`): a near-direct transliteration of
  Oppen, with consistent and inconsistent boxes (`pp_open_box`,
  `pp_open_hbox`, `pp_open_vbox`, `pp_open_hvbox`).
- **Lean 4** (`src/Lean/Util/Format.lean`): a `Format` IR that compiles down
  to an Oppen-style streaming algorithm.
- **Erlang `prettypr`**: also Oppen.

The reason these languages picked Oppen over Wadler is exactly the memory
bound. Compilers print very large terms (kernel proofs in Lean!) and
holding the full document in memory was not acceptable in the 1980s, and
arguably still is not on a memory-tight CI runner.

## What the algorithm cannot do

Oppen's per-block flat-or-broken decision is *greedy*: it commits the
moment a block's width exceeds the buffer. This sometimes produces
sub-optimal layouts when a slightly more aggressive break would have made
the rest of the line fit.

The same greedy weakness affects Wadler 1998 (course 0005); only Bernardy
2017 (course 0009) provides true optimality. Most production formatters
accept the greedy weakness in exchange for the linear runtime.

## Exercises

**Easy.** Use the [`Printer`] interface directly to format
`if c then t else e`. The whole expression is a single consistent group;
two soft `Break`s separate the keywords.

**Medium.** Format a function call `f(a1, ..., an)` using an inconsistent
group, so the renderer can pack as many arguments as possible on each
line.

**Hard.** Implement a block formatter `{ s1; s2; ... }` using a consistent
group with an offset. Pay attention to the trailing `}` that should appear
on its own line in the broken case.

## References

- [Oppen1980], the foundational paper.
- *OCaml's Format module*: an implementation guide, https://v2.ocaml.org/api/Format.html
- The Erlang `prettypr` source.
- Lean 4's `src/Lean/Data/Format.lean`.
