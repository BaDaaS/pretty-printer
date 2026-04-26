//! Reference solutions for course 0011.

#[allow(unused_imports)]
use crate::{Diagnostic, LinterReport, Severity};

pub fn easy_engine_family(formatter: &str) -> &'static str {
    match formatter {
        "rustfmt" => "hybrid",
        "prettier" => "wadler",
        "dprint-core" => "wadler",
        "ruff" | "ruff-format" => "wadler",
        "black" => "wadler",
        "ocamlformat" => "wadler",
        "gofmt" => "oppen",
        "ocaml-format" => "oppen",
        "clang-format" => "bernardy",
        "dart-format" => "bernardy",
        "lean-format" => "oppen",
        "elm-format" => "wadler",
        _ => "hybrid",
    }
}

#[derive(Debug, Clone)]
pub enum TrailingComma {
    None,
    Es5,
    All,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub width: usize,
    pub tab_size: usize,
    pub use_tabs: bool,
    pub trailing_comma: TrailingComma,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            width: 80,
            tab_size: 2,
            use_tabs: false,
            trailing_comma: TrailingComma::Es5,
        }
    }
}

pub fn hard_dprint_core_summary() -> (&'static str, &'static str) {
    (
        "dprint-core",
        "Same Lindig-style fits/mode core as ours, but operates on a flat \
         token stream from the host language and supports per-language \
         plugins via WebAssembly.",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easy_prettier_is_wadler() {
        assert_eq!(easy_engine_family("prettier"), "wadler");
    }

    #[test]
    fn easy_gofmt_is_oppen() {
        assert_eq!(easy_engine_family("gofmt"), "oppen");
    }

    #[test]
    fn easy_clang_is_bernardy() {
        assert_eq!(easy_engine_family("clang-format"), "bernardy");
    }

    #[test]
    fn medium_default_matches_prettier() {
        let c = Config::default();
        assert_eq!(c.width, 80);
        assert_eq!(c.tab_size, 2);
        assert!(!c.use_tabs);
    }
}
