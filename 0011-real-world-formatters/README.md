# 0011 - Real-world formatters and linters

## Goal

Survey production formatters and linters and map each to one of the
algorithm families covered in courses
[0003 to 0009](../0003-oppen-1980/README.md). When you read the source of
any of them you should see the same `Doc`, `Group`, `Nest`, `fits` you
have already implemented.

## Engine families

| Family    | Course | Properties                              |
| --------- | ------ | --------------------------------------- |
| Oppen     | [0003](../0003-oppen-1980/README.md) | streaming, O(n) time, O(w) space        |
| Wadler    | [0005](../0005-wadler-1998/README.md), [0006](../0006-lindig-2000/README.md), [0007](../0007-leijen-2001/README.md) | algebraic, greedy, O(n)              |
| Bernardy  | [0009](../0009-bernardy-2017/README.md) | search, optimal, O(n * w)               |
| Hybrid    | -      | language-specific glue + one of above   |

## Tour

### `rustfmt`

- **Algorithm.** Hybrid. The original `rustfmt` was an Oppen-style
  visitor; the modern code uses many bespoke passes per syntax kind
  glued together with a manual layout policy.
- **IR.** A `Shape` (column budget + indent) is threaded through
  visitor methods.
- **Source.** <https://github.com/rust-lang/rustfmt/tree/master/src>.
  See `src/visitor.rs`, `src/shape.rs`, `src/expr.rs`.
- **Stack/memory.** Recursive visitors; each AST node allocates
  intermediate `String`s. Memory grows linearly with the AST.

### `prettier`

- **Algorithm.** Wadler. A Doc IR with `concat`, `indent`, `group`,
  `line`, `softline`, `hardline`, `align`, `dedent`. The renderer is a
  near-direct port of `wl-pprint`.
- **IR.** [JSON-shaped commands documented in
  `commands.md`](https://github.com/prettier/prettier/blob/main/commands.md).
- **Source.**
  <https://github.com/prettier/prettier/tree/main/src/document>.
- **Stack/memory.** Holds the entire document in memory; uses an
  explicit stack to avoid recursion. Has had stack-overflow CVEs.

### `dprint`

- **Algorithm.** Wadler/Lindig in Rust.
- **IR.** A typed enum, see
  <https://github.com/dprint/dprint/tree/main/crates/core/src/formatting>.
- **Plugins.** Per-language plugins (TypeScript, Markdown, JSON, TOML)
  are WASM modules.
- **Stack/memory.** O(n) memory; uses an arena-backed token vector.

### `black` and `ruff format`

- **Algorithm.** Both Wadler-flavoured. `black` is Python (uses
  `blib2to3` for parsing). `ruff format` is a Rust port using
  `dprint-core`.
- **Source.** <https://github.com/psf/black/blob/main/src/black/__init__.py>
  and <https://github.com/astral-sh/ruff/tree/main/crates/ruff_python_formatter>.
- **Note.** Both are *opinionated*: very few configuration knobs by
  design. The "Prettier philosophy".

### `ocamlformat`

- **Algorithm.** Wadler/Leijen on top of OCaml's `Fmt` library.
- **Source.** <https://github.com/ocaml-ppx/ocamlformat>.
- **IR.** Combinators built directly with `Fmt.()`/`Fmt.box`.

### `gofmt` / `goimports`

- **Algorithm.** Closest to "always break" with a few hard rules. The
  Go team famously *avoids* per-line layout decisions in favour of
  predictable, structural rules.
- **Source.** <https://pkg.go.dev/cmd/gofmt> and
  <https://pkg.go.dev/go/printer>. The `printer` package is an Oppen
  variant.
- **Note.** Configuration-free by design. Run-on-save culture.

### `clang-format`

- **Algorithm.** Constraint-based with a search procedure: closer to
  Bernardy than Wadler. `clang-format` minimises a *penalty* function
  combining line breaks, exceeded width, and continuation indent.
- **Source.** <https://github.com/llvm/llvm-project/tree/main/clang/lib/Format>.
- **Configuration.** The most-configured formatter ever shipped.

### `dart format`

- **Algorithm.** Bernardy-like. Bob Nystrom describes it in [*The
  Hardest Program I've Ever Written*](https://journal.stuffwithstuff.com/2015/09/08/the-hardest-program-ive-ever-written/).
  The author treats formatting as a *constraint solving* problem with
  a cost function.
- **Source.** <https://github.com/dart-lang/dart_style>.

### `elm-format`

- **Algorithm.** Wadler in Haskell.
- **Source.** <https://github.com/avh4/elm-format>.

### `topiary`

- **Algorithm.** Wadler/Lindig in Rust, formatter for tree-sitter
  grammars (Bash, OCaml, Nickel, Tree-sitter query, etc.). Each
  language gets a small `.scm`-like grammar of formatting rules.
- **Source.** <https://github.com/tweag/topiary>.

### Lean 4

- **Algorithm.** Oppen-style on top of `Std.Format`.
- **Source.** <https://github.com/leanprover/lean4/tree/master/src/Lean/PrettyPrinter>.
- **Status as of 2026.** Lean 4 *technically* has a pretty-printer but
  it is largely round-tripping through the elaborator and does not
  satisfy the idempotence law for many programs. This is the gap the
  course aims to fill.

## Linters

A linter shares the lexer/parser with a formatter but produces
diagnostics rather than rewritten source. Some shared infrastructure:

| Tool            | Language       | Engine                                    |
| --------------- | -------------- | ----------------------------------------- |
| `clippy`        | Rust           | rustc query + AST visitor                 |
| `eslint`        | JavaScript/TS  | ESTree visitor + per-rule plugins         |
| `ruff`          | Python         | `RustPython` AST + visitor passes          |
| `golangci-lint` | Go             | bundles many linters under one CLI         |
| `oclint`        | C/C++/Obj-C    | Clang AST visitor                         |
| `tflint`        | Terraform      | HCL AST visitor                           |
| `selene`        | Lua            | full-program type and lint                |

```rust fromFile:src/lib.rs#linter_report
/// A formatter that also reports semantic issues becomes a *linter*. Most
/// real-world tools blur the boundary; we give a tiny shared API.
#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub severity: Severity,
    pub message: String,
    pub line: usize,
    pub col: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Info,
    Warning,
    Error,
}

#[derive(Debug, Clone, Default)]
pub struct LinterReport {
    pub diagnostics: Vec<Diagnostic>,
}

impl LinterReport {
    pub fn push(&mut self, d: Diagnostic) {
        self.diagnostics.push(d);
    }
    pub fn is_clean(&self) -> bool {
        !self
            .diagnostics
            .iter()
            .any(|d| d.severity == Severity::Error)
    }
}
```

The `LinterReport` API above is shared by every linter we will
prototype in later courses.

## Theory: idempotence as a fixed-point

A formatter `F` should satisfy

```
F(s) = F(F(s))   (Idempotence)
```

i.e. `F` reaches a *fixed point* in one step. Equivalently, `F` is
*idempotent* in the algebraic sense (`F . F = F`). When a formatter
fails this property, every save flips the layout and developers stop
trusting the tool.

The mathematical way to enforce this: ensure `F` is *normalising* on
the syntactic equivalence class
`{s : parse(s) = parse(s_0)}`. The class has a unique normal form (the
formatter's chosen canonical layout), and `F` projects every member of
the class to that representative.

## Soundness

`F` must be *semantics-preserving*: for every program `s`,
`semantics(parse(F(s))) = semantics(parse(s))`. For total formatters
on syntactic source code this reduces to *parse round-trip*:
`parse(F(s)) = parse(s)`. For language servers and refactoring tools
the property is sometimes weakened to alpha-equivalence.

## Configurable vs opinionated

| Style           | Examples                          | Design philosophy                         |
| --------------- | --------------------------------- | ----------------------------------------- |
| Opinionated     | `gofmt`, `prettier`, `black`,     | "End the bikeshedding, ship a default"   |
|                 | `dart format`, `ruff format`      |                                           |
| Configurable    | `clang-format`, `rustfmt`,        | "Match the legacy codebase"               |
|                 | `eslint`, `ocamlformat`           |                                           |

Both can be implemented with the same engines. The difference is the
size of the user-facing config surface, not the algorithm.

## Exercises

**Easy.** For each formatter listed above, return its engine family.

**Medium.** Define the standard `Config` struct that `prettier` ships
and implement `Default::default()` matching its real defaults.

**Hard.** Pick `dprint-core` (or another formatter), read its source
and write a one-paragraph summary of how it differs from this course's
implementation.

## References

- [Yelland2022] *A new approach to optimal code formatting*,
  Google research,
  <https://research.google/pubs/pub44667/>.
- [Nystrom2015] *The hardest program I've ever written*,
  <https://journal.stuffwithstuff.com/2015/09/08/the-hardest-program-ive-ever-written/>.
- `prettier` design notes:
  <https://prettier.io/docs/en/technical-details>.
- `dprint` documentation:
  <https://dprint.dev/overview/>.
- The `gofmt` paper: Robert Griesemer, *Gofmt: Beautify Go programs*,
  Google internal talk, 2010, summarised at
  <https://go.dev/blog/gofmt>.
