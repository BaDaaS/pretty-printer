# 0017 - Pretty-printing macros

## Goal

Add a small *macro* layer to System F omega and print it. We do not
implement macro *expansion* (which crosses into operational semantics);
we implement only the *syntactic presentation*. The exercises step
towards expansion and hygiene.

## Theory

A macro is a syntax-to-syntax function defined at compile time:

```
macro name(p1, p2, ...) = body
```

Two big ideas distinguish macro systems:

- **Hygiene**: a hygienic macro guarantees that identifiers introduced
  by the macro body do not collide with identifiers from the caller's
  scope. The seminal paper is [Kohlbecker, Friedman, Felleisen, Duba
  1986][kfd-pdf]; the algorithm was substantially refined by [Clinger
  and Rees 1991][clinger-pdf].
- **Phasing / staging**: at what compile phase does the macro run?
  Read-time, expansion-time, type-checking-time? Matthew Flatt's
  *Composable and compilable macros* (ICFP 2002) establishes the
  modern Racket model.

[kfd-pdf]: https://users.cs.northwestern.edu/~clk800/macros/macros.pdf
[clinger-pdf]: https://www.cs.indiana.edu/~dyb/pubs/macrosthatwork.pdf

For the *pretty-printer* the only relevant subtlety is that a macro
definition has both a *signature* (what the printer must show
verbatim) and a *body* (which is itself a piece of source code, often
quoted). Printing the body requires printing the *quoted* fragment
in the same style as the rest of the program.

## AST

```rust fromFile:src/lib.rs#macro_ast
/// A macro definition as a *syntactic* construct.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacroDef {
    pub name: String,
    pub params: Vec<String>,
    /// Body is stored as a raw string for now; the real implementation
    /// would store an [`course_0014_parser::Expr`] (or rather a *quoted*
    /// fragment thereof).
    pub body_source: String,
}

/// A program is a sequence of macro definitions plus a single entry
/// expression.
#[derive(Debug, Clone)]
pub struct Program {
    pub macros: Vec<MacroDef>,
    pub entry_source: String,
}
```

The `body_source` is a `String` for simplicity; a real implementation
would store an `Expr` together with a *quotation level* (depth of the
syntactic quasi-quotation).

## Layout

```rust fromFile:src/lib.rs#macro_pretty
pub fn macro_def_to_doc(m: &MacroDef) -> Doc {
    let header = text(format!("macro {}({}) =", m.name, m.params.join(", ")));
    let body = text(m.body_source.clone());
    group(nest(2, concat(header, concat(line(), body))))
}

pub fn program_to_doc(p: &Program) -> Doc {
    let mut acc = course_0006_lindig_2000::nil();
    for m in &p.macros {
        acc = concat(
            acc,
            concat(macro_def_to_doc(m), course_0006_lindig_2000::Doc::Line),
        );
    }
    concat(acc, text(p.entry_source.clone()))
}

pub fn pretty_program(p: &Program, width: usize) -> String {
    course_0006_lindig_2000::pretty(width, program_to_doc(p))
}
```

Each definition is a single group: header (`macro name(...) =`) plus a
nested body. Flat:

```text
macro id(x) = x
```

Broken:

```text
macro id(x) =
  x
```

A program is a sequence of definitions separated by hard newlines,
followed by the entry expression.

## Connection to real macro systems

| System          | Hygiene | Phase | Pretty-printer notes               |
| --------------- | ------- | ----- | ---------------------------------- |
| Lisp `defmacro` | none    | 1     | trivial: print as plain S-expr     |
| Scheme `syntax-rules` | yes | 1   | print pattern + template           |
| Scheme `syntax-case` | yes  | many | tracks marks; printer must redact  |
| Racket | yes | many | full Flatt model                            |
| Rust `macro_rules!` | yes | 1 | matchers and transcribers            |
| Rust proc-macros | yes | n | TokenStream printers                  |
| OCaml ppx | n/a (compile-time) | 1 | structural (Camlp4 OK)             |
| Lean 4 `macro` | yes | many | pretty-printer round-trips through  |
|                 |         |       | the elaborator                     |

A pretty-printer for any of these has to make an editorial decision:
print the *unexpanded* form (preserving the macro call) or the
*expanded* form (showing the result of expansion). Most tools choose
the unexpanded form for readability; debug builds often have a
"--show-expanded" flag.

## Hygiene preview

Hygiene matters for printers because two distinct internal names may
collide at the source level after pretty-printing. The mitigation:
*alpha-rename* internal binders before printing. The exercises here
implement a toy version.

## Stack and memory

Same as course 0015: every macro adds one `Doc` per definition.
Real macro systems with quotation also store *syntax objects* (token
trees + scope sets); the printer must walk both layers, doubling the
work. For Racket the cost can be 10x the underlying expression.

## Exercises

**Easy.** Build and print `swap(p) = (snd p, fst p)`.

**Medium.** *Alpha rename:* implement a whole-word substitution and
demonstrate that it preserves token boundaries.

**Hard.** *Macro expansion:* given a macro `id(x) = x` and a call
`id(42)`, expand to `42`.

## References

- [Kohlbecker, Friedman, Felleisen, Duba 1986] *Hygienic macro
  expansion*, [PDF][kfd-pdf].
- [Clinger and Rees 1991] *Macros that work*, [PDF][clinger-pdf].
- [Flatt2002] *Composable and compilable macros*,
  <https://www.cs.utah.edu/plt/publications/macromod.pdf>.
- David Herman, *A theory of typed hygienic macros*, PhD thesis 2010,
  <http://dherman.github.io/phd-dissertation.pdf>.
- Stephen Tratt, *Domain-specific language design with the Lisp
  Reader*, 2007, blog post on practical macro printing.
