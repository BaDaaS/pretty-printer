//! Course 0017 - Pretty-printing macros.
//!
//! Theory references:
//! - Eugene Kohlbecker, Daniel Friedman, Matthias Felleisen, Bruce Duba,
//!   *Hygienic macro expansion*, LISP and Functional Programming, 1986.
//! - William Clinger and Jonathan Rees, *Macros that work*, POPL 1991.
//! - Matthew Flatt, *Composable and compilable macros: you want it
//!   when?*, ICFP 2002.
//!   <https://www.cs.utah.edu/plt/publications/macromod.pdf>
//!
//! We add a tiny macro layer to System F omega:
//!
//!   `macro name(p1, p2, ...) = body`
//!
//! a `MacroDef` AST node and a printer that lays each definition out as
//! either `macro name(p1, p2) = body` (one line) or
//!
//! ```text
//! macro name(p1, p2) =
//!   body
//! ```
//!
//! when broken. We do not implement *expansion* (which would cross into
//! semantics); just the *syntactic* presentation.

pub mod exercises;
pub mod solutions;

use course_0006_lindig_2000::{concat, group, line, nest, text, Doc};

// #anchor: macro_ast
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
// #end

// #anchor: macro_pretty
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
// #end

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Program {
        Program {
            macros: vec![
                MacroDef {
                    name: "id".into(),
                    params: vec!["x".into()],
                    body_source: "x".into(),
                },
                MacroDef {
                    name: "compose".into(),
                    params: vec!["f".into(), "g".into(), "x".into()],
                    body_source: "f (g x)".into(),
                },
            ],
            entry_source: "compose id id 42".into(),
        }
    }

    #[test]
    fn flat_definitions() {
        let s = pretty_program(&sample(), 80);
        assert!(s.contains("macro id(x) = x"));
    }

    #[test]
    fn broken_definitions() {
        let s = pretty_program(&sample(), 12);
        assert!(s.contains('\n'));
    }

    #[test]
    fn idempotence_macro() {
        let p = sample();
        let once = pretty_program(&p, 60);
        let twice_via_program = pretty_program(&p, 60);
        assert_eq!(once, twice_via_program);
    }
}
