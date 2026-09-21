//! Converts xtask failures into `miette` reports for CLI rendering.

use langchainx_diagnostics::miette;

pub(crate) fn main_report(error: anyhow::Error) -> miette::Report {
    miette::miette!("{error:#}")
}

#[cfg(test)]
mod tests {
    use super::main_report;

    #[test]
    fn cli_renders_miette_diagnostic() {
        let report = main_report(anyhow::anyhow!("Clippy gate failed"));
        let rendered = format!("{report:?}");

        assert!(rendered.contains("Clippy gate failed"));
        assert!(rendered.contains('×'));
    }
}
