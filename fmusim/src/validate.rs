use anstyle::Style;
use fmi_rs::validation::create_validation_report;
use std::io::IsTerminal;

pub fn validate_fmu(fmu_file: &str) -> anyhow::Result<()> {
    let red = Style::new()
        .bold()
        .fg_color(Some(anstyle::AnsiColor::BrightRed.into()));
    let green = Style::new()
        .bold()
        .fg_color(Some(anstyle::AnsiColor::BrightGreen.into()));

    let use_unicode = std::io::stderr().is_terminal();

    let term_width = term_size::dimensions().map(|(w, _)| w).unwrap_or(120);

    let report = create_validation_report(fmu_file, use_unicode, Some(term_width));

    let (pass, fail) = if use_unicode {
        ("\u{2714}", "\u{2716}")
    } else {
        ("[PASS]", "[FAIL]")
    };

    for section in &report.sections {
        let name = &section.name;

        if section.passed() {
            anstream::eprintln!("    {green}{pass} {name}{green:#}");
        } else {
            anstream::eprintln!("    {red}{fail} {name}{red:#}");
        }

        for problem in &section.problems {
            anstream::eprintln!("{problem}");
        }
    }

    if report.passed() {
        Ok(())
    } else {
        Err(anyhow::anyhow!("Validation failed"))
    }
}
