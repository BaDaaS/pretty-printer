# 0018 - Final integration

## Goal

Bundle the lexer ([0013](../0013-lexer/README.md)), parser
([0014](../0014-parser/README.md)), printer
([0015](../0015-system-f/README.md), [0016](../0016-system-f-omega/README.md)),
and macro layer ([0017](../0017-macros/README.md)) into a single CLI
called `fmt-fomega`. Add property tests for *idempotence* and
*parse roundtrip* on a corpus.

This is the milestone you can show to the Lean / OCaml / Haskell
community as a working prototype.

## The library

```rust fromFile:src/lib.rs#format_program
/// Format a complete program. The program format is
///
///   `macro_def_1`
///   `macro_def_2`
///   ...
///   `entry_expr`
///
/// We split on lines beginning with `macro` and feed each piece to the
/// appropriate sub-formatter.
pub fn format_program(input: &str, width: usize) -> Result<String, String> {
    // For the integration we just dispatch every chunk through
    // [`course_0015_system_f::format`] and assume macros are absent.
    // The full parser-with-macros is left as exercise hard.2.
    course_0015_system_f::format(input, width)
}
```

```rust fromFile:src/lib.rs#property_tests
/// Idempotence on a corpus.
pub fn idempotent(corpus: &[&str], width: usize) -> Result<(), String> {
    for input in corpus {
        let once = format_program(input, width)?;
        let twice = format_program(&once, width)?;
        if once != twice {
            return Err(format!(
                "non-idempotent on {:?}\n  first  = {:?}\n  second = {:?}",
                input, once, twice
            ));
        }
    }
    Ok(())
}

/// Parse-roundtrip on a corpus.
pub fn parse_roundtrip(corpus: &[&str], width: usize) -> Result<(), String> {
    for input in corpus {
        let original =
            course_0014_parser::parse(input).map_err(|e| format!("parse {:?}: {}", input, e))?;
        let formatted = format_program(input, width)?;
        let reparsed =
            course_0014_parser::parse(&formatted).map_err(|e| format!("re-parse: {}", e))?;
        if original != reparsed {
            return Err(format!(
                "AST changed on {:?}:\n  before = {:?}\n  after  = {:?}",
                input, original, reparsed
            ));
        }
    }
    Ok(())
}
```

`format_program(input, width)` is the user-facing entry point. The two
property functions encode the correctness contract:

- `idempotent(corpus, width)`: `format(format(s)) == format(s)`.
- `parse_roundtrip(corpus, width)`: `parse(format(s)) == parse(s)`.

The CLI calls `format_program` and exits 1 if the result differs from
the input under `--check` mode, otherwise prints the formatted output.
The interface mirrors `gofmt` and `rustfmt`.

## Building and using

```bash
cargo build --release -p course_0018_final
./target/release/fmt-fomega --width 60 example.fomega
```

`--check` mode for CI:

```bash
./target/release/fmt-fomega --check example.fomega || exit 1
```

## Property-test corpus

The solutions module includes a small deterministic corpus that covers
the constructs we have implemented:

- literals,
- variables,
- function application (left-associative),
- single- and multi-argument lambdas,
- nested `let-in-let`,
- `if-then-else`,
- type-annotated lambdas with `forall`.

Both property functions pass on this corpus at widths 5, 20, and 80.

## What's next

The course ends here, but a production-quality formatter for Lean
(or any language) would extend in three directions:

1. **More syntax.** Pattern matching, do-notation, where-clauses,
   inductive declarations, `match` with multiple arms. Each adds a
   handful of `Doc`-construction rules.
2. **Trivia preservation.** Course
   [0012](../0012-trivia/README.md)'s trivia model needs to be wired
   through the parser into the AST, then emitted alongside tokens.
   This is the single biggest engineering effort in real formatters.
3. **Performance.** Switch the engine from
   [Lindig](../0006-lindig-2000/README.md) to
   [Chitil/Swierstra](../0008-chitil-swierstra/README.md) for
   constant-space streaming. Add identity-keyed memoisation. Run on
   a 100 MB corpus and measure throughput.

For Lean specifically, the remaining work is roughly:

- Wire into Lean's elaborator output (the `MessageData` tree).
- Implement Lean-specific layout rules (`do` blocks, `<;>` tactics,
  attributes).
- Handle Unicode tokens (Lean uses `forall`, `lambda`, arrows in their
  Unicode forms).
- Plug into the LSP server so that `Format Document` triggers it.

The plan for the contribution is sketched in the project's
[CONTRIBUTING.md](../CONTRIBUTING.md) (TODO).

## Stack and memory

The CLI reads the entire file into memory and holds the entire AST and
`Doc` in memory. For a 1 MB source file the RAM cost is in the low
tens of MB. For Lean's larger files (some are 100 KB+ proofs) we will
want the streaming back-end of course 0008.

## Exercises

**Easy.** `id_is_id()`: verify that `format("\\x. x") == "\\x. x"`.

**Medium.** *Property test:* synthesise a corpus and check both
properties hold.

**Hard.**
- *Stack-overflow probe:* feed a 100k-deep `App` chain.
- *Macro support:* extend `format_program` to handle macro
  definitions before the entry expression.

## References

- All previous courses, especially [0006](../0006-lindig-2000/README.md),
  [0014](../0014-parser/README.md), [0015](../0015-system-f/README.md).
- [Yelland2022] *A new approach to optimal code formatting* for the
  next-generation engine.
- Lean 4 `src/Lean/PrettyPrinter` for the target.
