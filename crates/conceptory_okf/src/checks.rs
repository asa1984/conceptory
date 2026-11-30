mod adr;
pub mod index;
mod links;
mod okf;
pub mod terms;
mod types;
pub mod vocabulary;

use crate::{bundle::Bundle, diagnostic::Diagnostic, guides};

/// Runs the per-bundle checks, plus the checks that span OKF bundles, such as terms and avoided
/// words
pub fn run(bundles: &[Bundle]) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    types::check(bundles, &guides::load(), &mut diagnostics);
    for bundle in bundles {
        okf::check(bundle, &mut diagnostics);
        adr::check(bundle, &mut diagnostics);
        links::check(bundle, &mut diagnostics);
        index::check(bundle, &mut diagnostics);
    }
    terms::check(bundles, &mut diagnostics);
    vocabulary::check(bundles, &mut diagnostics);
    diagnostics
}
