# References

A consolidated bibliography for the course. Each entry is keyed by author and
year so it can be cited inline as `[Oppen1980]`.

## Pretty-printing algorithms

- **[Oppen1980]** Oppen, D. C. (1980). *Pretty-printing*. ACM Transactions on
  Programming Languages and Systems (TOPLAS), 2(4), 465 to 483.
  https://doi.org/10.1145/357114.357115
- **[Hughes1995]** Hughes, J. (1995). *The design of a pretty-printing
  library*. Advanced Functional Programming (LNCS 925).
  https://www.cs.tufts.edu/~nr/cs257/archive/john-hughes/pretty.pdf
- **[Wadler1998]** Wadler, P. (1998). *A prettier printer*. Article in *The
  Fun of Programming*, Palgrave Macmillan, 2003.
  https://homepages.inf.ed.ac.uk/wadler/papers/prettier/prettier.pdf
- **[Lindig2000]** Lindig, C. (2000). *Strictly pretty*. Technical report,
  Universitaet des Saarlandes.
  https://lindig.github.io/papers/strictly-pretty-2000.pdf
- **[Leijen2001]** Leijen, D. (2001). *PPrint: a prettier printer*. Department
  of Computer Science, Universiteit Utrecht. (Released as `wl-pprint`.)
- **[Chitil2005]** Chitil, O. (2005). *Pretty printing with lazy dequeues*.
  ACM TOPLAS, 27(1), 163 to 184.
- **[SwierstraChitil2009]** Swierstra, S. D. and Chitil, O. (2009). *Linear,
  bounded, functional pretty-printing*. Journal of Functional Programming,
  19(1), 1 to 16.
- **[Bernardy2017]** Bernardy, J.-P. (2017). *A pretty but not greedy
  printer*. Proceedings of ICFP 2017, 1(ICFP), 6:1 to 6:21.
  https://doi.org/10.1145/3110250
- **[Yelland2022]** Yelland, P. (2022). *A new approach to optimal code
  formatting*. Google research paper.
  https://research.google/pubs/pub44667/
- **[KiselyovPretty]** Kiselyov, O. *A pretty printer with selectable line
  widths*. https://okmij.org/ftp/Algorithms.html#pretty-printer

## Operator precedence and unparsing

- **[Ramsey1998]** Ramsey, N. (1998). *Unparsing expressions with prefix and
  postfix operators*. Software: Practice and Experience, 28(12), 1327 to
  1356. https://www.cs.tufts.edu/~nr/cs257/archive/norman-ramsey/unparse.pdf
- **[Pratt1973]** Pratt, V. R. (1973). *Top down operator precedence*. POPL
  1973. https://tdop.github.io/

## Layout, idempotence, and source-preserving printers

- **[deJonge2002]** de Jonge, M. (2002). *Pretty-printing for software
  reengineering*. Proceedings of ICSM 2002.
- **[BastenKlint2008]** Basten, B. and Klint, P. (2008). *DeFacto: Language
  parametric fact extraction from source code*. SLE 2008.
- **[NeumannGrothoff2013]** A roundtrip-checked formatter design (used in
  Mathematica/Wolfram and in IDEs). See discussions in the Roslyn and Babel
  trees.

## Lambda calculus, System F, and type theory background

- **[Pierce2002]** Pierce, B. C. (2002). *Types and Programming Languages*.
  MIT Press. (Chapters 5, 9, 22, 23, 30.)
- **[Girard1972]** Girard, J.-Y. (1972). *Interpretation fonctionnelle et
  elimination des coupures de l'arithmetique d'ordre superieur*. PhD thesis,
  Universite Paris 7. (Original presentation of System F.)
- **[Reynolds1974]** Reynolds, J. C. (1974). *Towards a theory of type
  structure*. Programming Symposium, Paris.

## Macros and metaprogramming

- **[KohlbeckerEtAl1986]** Kohlbecker, E. et al. (1986). *Hygienic macro
  expansion*. LISP and Functional Programming.
- **[ClingerRees1991]** Clinger, W. and Rees, J. (1991). *Macros that work*.
  POPL 1991.

## Real-world formatters

- **rustfmt**: https://github.com/rust-lang/rustfmt - implements an
  IR-and-rule-based formatter. See `rustfmt-core/rustfmt-lib/src/`.
- **prettier**: https://github.com/prettier/prettier - based on Wadler's
  algorithm via the `commands` IR. See
  https://github.com/prettier/prettier/blob/main/commands.md
- **dprint**: https://github.com/dprint/dprint - a Wadler-style core in Rust.
- **black**: https://github.com/psf/black - "the uncompromising Python
  formatter", AST-based.
- **ruff**: https://github.com/astral-sh/ruff - Rust reimplementation that
  also formats Python.
- **ocamlformat**: https://github.com/ocaml-ppx/ocamlformat - implemented on
  top of a `Fmt` combinator library.
- **gofmt**: https://pkg.go.dev/cmd/gofmt - canonical formatter for Go,
  intentionally configuration-free.

## Lean / Mathlib

- Lean 4's pretty-printer: `src/Lean/PrettyPrinter` in the Lean 4 source.
  https://github.com/leanprover/lean4/tree/master/src/Lean/PrettyPrinter
- Lean 4's `Std.Format` module: a Wadler-style document type.
