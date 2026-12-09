use super::common::print_warnings;
use crate::config::Config;
use crate::error::StitchError;
use crate::platform::Platform;
use crate::report;
use crate::store;

pub(crate) fn cmd_doctor(root: &std::path::Path, json: bool) -> Result<(), StitchError> {
    if json {
        return report::run_json("doctor", None, || {
            let loaded =
                Config::load(root).map_err(|e| Box::new((StitchError::from(e), Vec::new())))?;
            let platform = Platform::detect();
            let result = store::doctor(root, &loaded, &platform);
            let data = report::doctor(&result);
            let warnings = loaded.warnings;
            if data.summary.errors > 0 {
                let error = StitchError::doctor(data.summary.errors);
                report::write_data_error("doctor", data, &error, warnings);
            }
            Ok((data, warnings))
        });
    }

    let loaded = Config::load(root)?;
    print_warnings(&loaded);
    let platform = Platform::detect();

    println!("Checking stitch health...\n");

    let result = store::doctor(root, &loaded, &platform);

    for finding in &result.findings {
        let label = match finding.severity {
            store::Severity::Info => "[info] ",
            store::Severity::Warning => "[warn] ",
            store::Severity::Error => "[error]",
        };
        println!("  {label} {}", finding.message);
    }

    let (errors, warnings, info) =
        result
            .findings
            .iter()
            .fold((0, 0, 0), |acc, f| match f.severity {
                store::Severity::Error => (acc.0 + 1, acc.1, acc.2),
                store::Severity::Warning => (acc.0, acc.1 + 1, acc.2),
                store::Severity::Info => (acc.0, acc.1, acc.2 + 1),
            });
    println!("{}", summary_line(errors, warnings, info));

    if errors > 0 {
        Err(StitchError::doctor(errors))
    } else {
        Ok(())
    }
}

/// Human summary for `stitch doctor`. Info findings are status, not issues:
/// they are reported next to the issue total, never counted in it.
fn summary_line(errors: usize, warnings: usize, info: usize) -> String {
    let issues = errors + warnings;
    if issues + info == 0 {
        return "  All checks passed ✓".to_string();
    }
    let mut line = format!(
        "\n  {} ({}, {})",
        count(issues, "issue", "issues"),
        count(errors, "error", "errors"),
        count(warnings, "warning", "warnings"),
    );
    if info > 0 {
        line.push_str(&format!(", {info} info"));
    }
    line
}

fn count(n: usize, singular: &str, plural: &str) -> String {
    format!("{n} {}", if n == 1 { singular } else { plural })
}

#[cfg(test)]
mod tests {
    use super::summary_line;

    #[test]
    fn info_findings_are_not_counted_as_issues() {
        assert_eq!(summary_line(0, 0, 0), "  All checks passed ✓");
        assert_eq!(
            summary_line(0, 0, 1),
            "\n  0 issues (0 errors, 0 warnings), 1 info"
        );
    }

    #[test]
    fn issue_counts_use_singular_and_plural_wording() {
        assert_eq!(
            summary_line(1, 0, 1),
            "\n  1 issue (1 error, 0 warnings), 1 info"
        );
        assert_eq!(summary_line(0, 2, 0), "\n  2 issues (0 errors, 2 warnings)");
        assert_eq!(
            summary_line(2, 1, 3),
            "\n  3 issues (2 errors, 1 warning), 3 info"
        );
    }
}
