//! Course 0011 - Survey of real-world formatters.
//!
//! This course is mostly conceptual: see the [README](../README.md) for the
//! actual content. The Rust code here only provides a small `LinterReport`
//! type that subsequent courses reuse.

pub mod exercises;
pub mod solutions;

// #anchor: linter_report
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
// #end

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_report_is_clean() {
        assert!(LinterReport::default().is_clean());
    }

    #[test]
    fn error_makes_unclean() {
        let mut r = LinterReport::default();
        r.push(Diagnostic {
            severity: Severity::Error,
            message: "x".into(),
            line: 1,
            col: 1,
        });
        assert!(!r.is_clean());
    }
}
