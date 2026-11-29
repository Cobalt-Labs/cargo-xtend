use colored::Colorize;
use std::fmt;

/// Outcome level for a single doctor check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Pass,
    Warn,
    Fail,
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Status::Pass => write!(f, "{}", "[✓]".green().bold()),
            Status::Warn => write!(f, "{}", "[!]".yellow().bold()),
            Status::Fail => write!(f, "{}", "[✗]".red().bold()),
        }
    }
}

/// Result of a single diagnostic check.
#[derive(Debug, Clone)]
pub struct CheckResult {
    pub label: String,
    pub status: Status,
    pub summary: String,
    pub details: Vec<String>,
    pub hint: Option<String>,
}

impl CheckResult {
    pub fn pass(label: impl Into<String>, summary: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            status: Status::Pass,
            summary: summary.into(),
            details: Vec::new(),
            hint: None,
        }
    }

    pub fn warn(label: impl Into<String>, summary: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            status: Status::Warn,
            summary: summary.into(),
            details: Vec::new(),
            hint: None,
        }
    }

    pub fn fail(label: impl Into<String>, summary: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            status: Status::Fail,
            summary: summary.into(),
            details: Vec::new(),
            hint: None,
        }
    }

    pub fn with_details(mut self, details: Vec<String>) -> Self {
        self.details = details;
        self
    }

    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }
}

/// Aggregated checklist report across all checks.
#[derive(Debug, Default)]
pub struct DoctorReport {
    pub checks: Vec<CheckResult>,
}

impl DoctorReport {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, check: CheckResult) {
        self.checks.push(check);
    }

    pub fn extend(&mut self, checks: impl IntoIterator<Item = CheckResult>) {
        self.checks.extend(checks);
    }

    pub fn counts(&self) -> (usize, usize, usize) {
        let mut passed = 0;
        let mut warned = 0;
        let mut failed = 0;

        for check in &self.checks {
            match check.status {
                Status::Pass => passed += 1,
                Status::Warn => warned += 1,
                Status::Fail => failed += 1,
            }
        }

        (passed, warned, failed)
    }

    pub fn has_failures(&self) -> bool {
        self.checks.iter().any(|c| c.status == Status::Fail)
    }

    pub fn print(&self) {
        for check in &self.checks {
            println!("{} {} ({})", check.status, check.label.bold(), check.summary);
            for detail in &check.details {
                println!("    - {}", detail);
            }
            if let Some(hint) = &check.hint {
                println!("    {} {}", "hint:".cyan(), hint);
            }
        }

        let (passed, warned, failed) = self.counts();
        println!();

        if failed > 0 {
            println!(
                "{}",
                format!(
                    "Doctor found issues: {} passed, {} warning(s), {} failed",
                    passed, warned, failed
                )
                .red()
                .bold()
            );
        } else if warned > 0 {
            println!(
                "{}",
                format!(
                    "Doctor summary: {} passed, {} warning(s), 0 failed",
                    passed, warned
                )
                .yellow()
                .bold()
            );
        } else {
            println!(
                "{}",
                format!("Doctor summary: {} passed, 0 warnings, 0 failed", passed)
                    .green()
                    .bold()
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_counts_and_failure_flag() {
        let mut report = DoctorReport::new();
        report.push(CheckResult::pass("Metadata", "ok"));
        report.push(CheckResult::warn("Dependencies", "1 heavy"));
        assert!(!report.has_failures());
        assert_eq!(report.counts(), (1, 1, 0));

        report.push(CheckResult::fail("Build", "write error"));
        assert!(report.has_failures());
        assert_eq!(report.counts(), (1, 1, 1));
    }
}
