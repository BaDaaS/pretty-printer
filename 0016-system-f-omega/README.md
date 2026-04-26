# 0016 - Pretty-printer for System F omega

## Goal

Extend course [0015's printer](../0015-system-f/README.md) to handle
*type-level computation*: type-level lambdas, type-level applications,
and kinds. This is System F omega (F^ω), the type theory of
higher-kinded polymorphism.

## Theory: F omega

System F (course 0015) lets us abstract over types. F omega goes one
step further: it lets us abstract over *type constructors*. Adding
type-level lambdas requires a *kind system* to classify types.

The grammar:

```
K ::= * | K1 => K2

T ::= A | T -> T | forall A : K. T | \\A : K. T | T1 T2

e ::= ...   (same as System F)
```

The kind `*` is the kind of all (well-formed) types. `K1 => K2` is the
kind of type constructors. For example:

| Type             | Kind           |
| ---------------- | -------------- |
| `Int`, `Bool`    | `*`            |
| `List`, `Option` | `* => *`       |
| `Map`            | `* => * => *`  |
| `Functor`        | `(* => *) => *` (sort of)  |

The "sort of" is because `Functor` is really a type-class predicate;
in pure F omega we represent it as a record of operations whose type
mentions the type constructor.

The classical references:

- [Pierce, TAPL chapter 30][tapl] introduces F omega step-by-step on
  top of F.
- [Pfenning, F omega lecture notes][pfenning].

[tapl]: https://www.cis.upenn.edu/~bcpierce/tapl/
[pfenning]: http://www.cs.cmu.edu/~fp/courses/15814-f18/lectures/13-fomega.pdf

## What changes from course 0015

The parser and printer of course
[0014](../0014-parser/README.md)/[0015](../0015-system-f/README.md)
already handle kinds (`Star`, `Arrow`) and type-level lambda
(`Type::TyLam`, `Type::App`). This crate is mostly a *test-suite* for
F-omega-specific layouts plus convenience wrappers:

```rust fromFile:src/lib.rs#fomega_helpers
/// `format_with_kinds(input, width)`: for now, identical to
/// [`format`]; the printer of [`crate`]'s parent crate already handles
/// kinds. Kept here to give F-omega-specific examples a home.
pub fn format_with_kinds(input: &str, width: usize) -> Result<String, String> {
    course_0015_system_f::format(input, width)
}

/// Build a small "type constructor" sample: `forall F : * => *. F Int`.
pub fn higher_kinded_sample() -> &'static str {
    "\\f : forall F : * => *. F Int. f"
}
```

## Layout examples

### A kind annotation

```text
input:  \\F : (* => *) => * => *. F
width:  80
output: \\F : (* => *) => * => *. F
```

The kind `(* => *) => * => *` parens-correctly: `=>` is right-
associative, so `(K1 => K2) => K3` requires parens around `K1 => K2`
to override.

### A functor signature

```text
input:  \f : forall F : * => *. (forall A B. (A -> B) -> F A -> F B) -> F. f
width:  40
output:
\f :
  forall F : * => *.
    (forall A B. (A -> B) -> F A -> F B) -> F.
  f
```

The body breaks under the binder; the inner `forall` re-breaks if
needed.

## Theory: parametricity (Wadler 1989)

System F's parametric polymorphism enjoys [theorems for free!][free].
For any closed term

```
e : forall A. A -> A
```

we can *prove* `e = \x. x` (the identity) without inspecting `e`'s
implementation. This is one of the most useful properties of any type
system and it transfers directly to F omega.

[free]: https://homepages.inf.ed.ac.uk/wadler/papers/free/free.ps

For our pretty-printer this matters because it bounds how rich a type
language we *need* to format: F omega is enough for ML-style modules,
Haskell type classes, and dependent-types-via-records (Cayenne, ML
modules).

## Comparison with other type theories

| System | Universes | What it adds |
| --- | --- | --- |
| STLC | 1 | functions |
| System F | 2 | quantifiers over types |
| System F omega | 3 | type-level computation |
| Calculus of constructions (CoC) | omega | quantifiers over kinds |
| Martin-Lof type theory | omega | dependent types |
| Lean 4's type theory | omega + (impredicative Prop) + (proof irrelevance) | full mathematics |

Each row's printer needs the previous row's printer plus per-row
extensions. Lean 4 effectively needs printing for *all of these*,
which is why its existing printer is so complex.

## Connection to Lean 4

Lean 4's `MessageData` and `Format` modules deal in a richer language
than F omega: dependent function types, inductive types, `let`-as-
expression, holes, mvars, universe polymorphism. Each adds another
two or three pretty-printing rules. The structure, however, remains:
choose a `Doc`, run a Wadler/Oppen renderer.

## Stack and memory

Same costs as course 0015. F omega's *kind* tree is bounded (at most
20 nesting levels in practice), so kind printing is essentially `O(1)`.

## Exercises

**Easy.** Print the kind `(* => *) => * => *`.

**Medium.** *Functor type:* pretty-print
`forall F : * => *. (forall A B. (A -> B) -> F A -> F B) -> F` at
width 30 and report where the breaks land.

**Hard.** *State monad:* pretty-print a fragment of the State monad
in F omega.

## References

- [Pierce2002] *Types and Programming Languages*, MIT Press,
  chapter 30.
- [Pfenning] *Lecture notes on F omega*, [PDF][pfenning].
- [Wadler1989] *Theorems for free!*, [PDF][free].
- Mark P. Jones, *A theory of qualified types*, ESOP 1992: an
  influential extension to F omega for type classes.
- [Idris 2 design notes](https://www.idris-lang.org/) for a modern
  language built on F-omega-plus extensions.
