# 0000 - Introduction

## Goal

Set up the workspace, agree on what a pretty-printer is, and look at the
research landscape we will work through over the next eighteen courses.

## What is a pretty-printer?

A pretty-printer (or formatter) is a function that turns a piece of structured
data, usually a syntax tree or an intermediate document, into a string of
source code that

- parses back to a tree alpha-equivalent to the input (soundness),
- fits in a requested column width whenever possible,
- is idempotent: pretty-printing twice gives the same result as pretty-printing
  once,
- looks good to a human reader.

The first three are objective. The fourth is subjective and is where every
formatter design begins to diverge.

```rust fromFile:src/lib.rs#hello_pretty_printing
/// The simplest possible pretty-printer: print a string as-is.
/// We will replace this with progressively richer versions in every
/// subsequent course.
pub fn hello_pretty_printing() -> String {
    String::from("hello, pretty-printing")
}
```

The Rust signature in its simplest form is just `T -> String`. We will refine
that signature throughout the course; here is one version that captures the
three formal properties:

```rust fromFile:src/lib.rs#pretty_printer_signature
/// A pretty-printer is a function `T -> String` where `T` is some
/// abstract syntactic structure (an AST, a `Doc`, a token stream, etc.)
/// and the resulting string is required to satisfy at least:
///
///   1. Soundness: parsing the string back yields a tree alpha-equivalent
///      to the input.
///   2. Idempotence: pretty-printing a pretty-printed string is a no-op
///      modulo whitespace.
///   3. Width-respecting: no line exceeds the requested width unless a
///      single token is longer than the width.
pub trait PrettyPrinter<T> {
    fn pretty(&self, tree: &T, width: usize) -> String;
}
```

## Why the problem is hard

Naive printing (`Display::fmt` calling `Display::fmt` recursively) gives you a
function from tree to string in linear time. It is also wrong, for two reasons:

1. **Width.** A nested expression that does not fit on a line must be broken,
   but the decision of *where* to break can only be made by looking ahead at
   the rest of the line.
2. **Indentation.** When you break a line you must re-establish the indent
   appropriate to the surrounding construct, and a printer that was written as
   a recursive `Display` cannot easily know how deep it is.

Course 0001 makes the failure concrete; course 0002 introduces the document
algebra that solves both problems uniformly; courses 0003 to 0009 each
implement a different complete algorithm.

## Taxonomy of algorithms

```rust fromFile:src/lib.rs#pretty_complexity
/// A useful taxonomy of algorithms by asymptotic cost. `n` is the size of
/// the input document; `w` is the requested width.
///
/// | Algorithm                    | Time           | Space    |
/// | ---------------------------- | -------------- | -------- |
/// | Naive concat (course 0001)   | O(n)           | O(n)     |
/// | Oppen 1980 (course 0003)     | O(n)           | O(w)     |
/// | Wadler 1998 (course 0005)    | O(n) lazy      | O(n)     |
/// | Lindig 2000 (course 0006)    | O(n)           | O(n)     |
/// | Chitil/Swierstra 2005-2009   | O(n)           | O(w)     |
/// | Bernardy 2017 (course 0009)  | O(n * w)       | O(n * w) |
pub fn complexity_table_size() -> usize {
    6
}
```

The history (very abridged):

- **Pre-1980.** Everyone hand-wrote `printf`-style formatters. Lisp's
  `pprint` (Smith, late 1970s) and Smalltalk's `printOn:` were the first
  popular reusable formatters but lacked a principled width policy.
- **1980.** Derek Oppen publishes the streaming two-stack algorithm in TOPLAS.
  This is the first algorithm that hits O(n) time and O(w) space, and it
  remains the algorithm used inside many compilers today (e.g. Lean 4 and
  Erlang derivatives).
- **1995.** John Hughes publishes *The design of a pretty-printing library*
  in the Advanced Functional Programming summer school notes. Hughes
  introduces the *combinator* style: a `Doc` type with operators like `<>`
  (concat), `$$` (above), `nest`, and a non-deterministic choice operator
  `<|>`. The library shipped in GHC for many years.
- **1998.** Philip Wadler publishes *A prettier printer*. He shrinks Hughes'
  API to seven primitives and gives an equational specification together
  with a proof that a one-page implementation realises it. This is the
  algorithm most modern formatters (`prettier`, `dprint`, Elm, Idris, Roc)
  base themselves on.
- **2000.** Christian Lindig publishes *Strictly pretty*: Wadler's algorithm
  re-derived without laziness, suitable for ML, OCaml, and Rust. We follow
  Lindig closely from course 0006 onwards.
- **2001.** Daan Leijen ports the algorithm to Haskell as `wl-pprint` and
  adds a large suite of derived combinators (`align`, `hang`, `fillSep`).
- **2005-2009.** Olaf Chitil and Doaitse Swierstra reduce the memory cost
  to genuinely O(w), the same as Oppen, while retaining the algebraic API.
- **2017.** Jean-Philippe Bernardy shows in *A pretty but not greedy printer*
  that Wadler's algorithm is greedy and can produce sub-optimal layouts.
  He proposes a Pareto-frontier search that is O(n * w) but always optimal.
- **2022.** Phillip Yelland (Google) revisits the problem for industrial
  formatters and proposes a constraint-system formulation, used internally
  in Google's tooling.

We will read and re-implement each of these.

## A worked timeline of how a pretty-printer is structured

A modern formatter has roughly four pipeline stages:

```
source  -- lex -->  tokens  -- parse -->  AST  -- to_doc -->  Doc  -- render -->  source'
```

- The **lexer** preserves trivia (whitespace and comments) so that the
  formatter can reattach them to the surrounding tokens. (Course 0013.)
- The **parser** builds either a Concrete or an Abstract Syntax Tree.
  Concrete trees keep every token; abstract trees throw away parentheses
  and keep only meaningful structure. Both are useful; we will use a hybrid.
  (Course 0014.)
- `to_doc` is the function that converts the AST to a `Doc`. Most of the
  language-specific work happens here.
- `render` is the *engine* (Wadler, Bernardy, etc.) that converts a `Doc`
  into a final string. The engine is generic across languages.

The reason this decomposition is the standard is that it lets the engine be
written once, optimised, and reused. The language-specific code only ever
deals in the algebra of `Doc`.

## Soundness and idempotence are checkable

Two cheap property tests catch the vast majority of formatter bugs.

- **Soundness:** parse, format, parse, compare ASTs. (We will implement this
  in course 0018.)
- **Idempotence:** format, format, compare strings.

The exercises below let you write the idempotence checker.

## Exercises

The exercises file is `src/exercises.rs`; reference solutions are in
`src/solutions.rs` and tested by `cargo test`.

**Easy.** Return the canonical name of the central data structure used in
every algorithm from Hughes 1995 onward. (Hint: it is three letters.)

**Medium.** Write `max_line_width(s: &str) -> usize`: the length of the
longest line in `s`. Every later renderer needs this measurement.

**Hard.** Write `check_idempotent(f, corpus)`: given a string-to-string
function and a corpus of test inputs, decide whether `f(f(x)) == f(x)` for
every `x` in the corpus, and return a counterexample if not.

## References

- Smith, *Lisp `pprint`*, 1970s.
- [Oppen1980], the foundational paper.
- [Hughes1995], the first combinator library.
- [Wadler1998], the algebraic minimisation.
- [Yelland2022] for an industrial perspective.
- The Lean 4 source under `src/Lean/PrettyPrinter` for what we are eventually
  trying to contribute to.
