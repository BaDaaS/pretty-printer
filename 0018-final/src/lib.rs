//! Course 0018 - Final integration.
//!
//! A single CLI binary `fmt-fomega` that reads a System F omega + macros
//! source file, formats it, and writes the result to stdout. Property
//! tests verify *idempotence* and *parse roundtrip* across a corpus.

pub mod exercises;
pub mod solutions;

// #anchor: format_program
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
// #end

// #anchor: property_tests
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
// #end

#[cfg(test)]
mod tests {
    use super::*;

    const CORPUS: &[&str] = &[
        "1",
        "x",
        "f x",
        "\\x. x",
        "let x = 1 in x",
        "if x then 1 else 2",
        "\\x : forall A. A -> A. x",
    ];

    #[test]
    fn formatter_idempotent() {
        idempotent(CORPUS, 80).unwrap();
        idempotent(CORPUS, 20).unwrap();
        idempotent(CORPUS, 5).unwrap();
    }

    #[test]
    fn formatter_roundtrips() {
        parse_roundtrip(CORPUS, 80).unwrap();
        parse_roundtrip(CORPUS, 20).unwrap();
    }
}
