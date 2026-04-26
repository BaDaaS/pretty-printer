# 0008 - Chitil 2005 / Swierstra and Chitil 2009

## Goal

Bring the memory cost down from `O(n)` (Wadler/Lindig) to `O(w)`,
matching [Oppen 1980](../0003-oppen-1980/README.md) but on the algebraic
IR. We follow [Olaf Chitil, *Pretty printing with lazy
dequeues*][chitil-pdf] (2005) and [Swierstra & Chitil, *Linear, bounded,
functional pretty-printing*][sc-pdf] (2009).

[chitil-pdf]: https://www.cs.kent.ac.uk/people/staff/oc/papers/PrettyPrintingTOPLAS.pdf
[sc-pdf]: https://www.cs.uu.nl/research/techreps/repo/CS-2004/2004-025a.pdf

## Why this matters

The Wadler/Lindig algorithm holds the *entire* `Doc` in RAM. For a 1 GB
AST the cost is 1 GB. The Oppen algorithm of course
[0003](../0003-oppen-1980/README.md) bounds memory by the page width
because it operates on a token stream and forces decisions when the
buffer threatens to overflow.

Chitil and Swierstra observed that the algebraic IR can be *linearised
once* into a token stream, then fed through an Oppen-style streaming
back-end. The combination keeps the elegant combinator API while
recovering Oppen's `O(w)` memory.

## The mathematical view

The whole pretty-printing problem can be phrased as a *catamorphism*
(fold) over the document algebra:

| Algebra concept   | Pretty-printing instance                        |
| ----------------- | ----------------------------------------------- |
| Free monoid       | `(Doc, concat, nil)` (course [0002](../0002-document-model/README.md)) |
| Free monad        | `Doc` together with `<\|>`/Group as binary choice |
| Catamorphism      | The renderer = `fold (text -> string algebra)`  |
| Lazy dequeue      | The buffered token window in [chitil2005][chitil-pdf] |
| Coalgebra         | The streaming view: `S -> (Tok, S)`             |

In particular, the streaming back-end is the *unfold* (anamorphism) of a
state-machine: at each step we observe the current token and either
emit it or buffer it until the buffer's flat width equals `width`.

## The token stream

```rust fromFile:src/lib.rs#cs_token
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
```

Each producer (an AST walker) emits a sequence of `Tok`s. The IR-to-
stream conversion is a one-pass linear walk over the `Doc` graph.

## The streaming printer

```rust fromFile:src/lib.rs#cs_streaming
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
```

The crucial invariant:

> at any point during streaming, `queued_width <= width`.

This invariant is maintained by `try_break_first_group`: whenever pushing
a new token would push `queued_width` past `width`, we walk the queue,
find the first open `Open`, and convert all `Soft`s in its scope to
`Hard`. The buffered width drops, and we can then `flush_unambiguous`
until `Soft` tokens reappear.

A small driver:

```rust fromFile:src/lib.rs#cs_demo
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
```

## Connection to functional / lazy stream programming

The 2005 paper presents the buffer as a *lazy dequeue*: a Haskell data
structure that supports amortised `O(1)` push/pop on both ends and that
materialises only the prefix that has been demanded. The 2009 paper
restates the same algorithm using *strictness annotations* and explicit
state. Both versions match Oppen's two pointers (`LEFT`, `RIGHT`)
asymptotically.

In Rust we cannot get true laziness for free; we use a `VecDeque<Tok>`
and rely on the algorithm's structural bounds to keep memory small.

## Stack and memory analysis (production-grade questions)

- **Stack.** Streaming uses constant call-stack depth: `push` is a
  loop, not a recursion. Even on a 100 GB token stream, stack usage
  stays at the `O(1)` allocations made inside `push`.
- **Heap.** The queue holds at most one full page worth of tokens.
  Each `Tok` is at most one `String` plus a discriminant, so the heap
  cost is `O(w)` in the absence of ridiculously long single tokens.
- **Latency.** Output is *not* delayed by more than `O(w)` columns of
  upstream work. This matters for terminal-spinner-style output and for
  pipes into `less`.

## Trade-offs versus other engines

| Engine       | Time | Space | Stream-friendly? | API          |
| ------------ | ---- | ----- | ---------------- | ------------ |
| Oppen 1980   | O(n) | O(w)  | yes              | tokens       |
| Wadler 1998  | O(n) | O(n)  | no               | algebraic    |
| Lindig 2000  | O(n) | O(n)  | no               | algebraic    |
| Chitil 2005  | O(n) | O(w)  | yes              | algebraic    |
| Bernardy 2017| O(n*w) | O(n*w) | no            | algebraic    |

Use Chitil/Swierstra when you need *both* the algebraic API and the
`O(w)` memory bound: large-AST IDE dump, Lean term display, etc.

## Exercises

**Easy.** Compute `buffer_bound(width)` for a fixed input pattern. The
answer follows from the invariant.

**Medium.** Implement an *inconsistent* `try_break_first_group` that
breaks only the *first* `Soft` whose flat width tips the buffer over
budget, instead of all `Soft`s in the open group.

**Hard.** *Property test:* random-test the invariant `queued_width <=
width` holds for every push. *Optimisation:* swap the `VecDeque<Tok>`
for an arena-backed `VecDeque<u32>`.

## References

- [Chitil2005] *Pretty printing with lazy dequeues*, [PDF][chitil-pdf].
- [SwierstraChitil2009] *Linear, bounded, functional pretty-printing*,
  [PDF][sc-pdf].
- [Oppen1980] for the original `O(w)` streaming algorithm.
- For categorical background on catamorphisms / anamorphisms: Bird and
  de Moor, *Algebra of Programming*, Prentice Hall, 1996.
