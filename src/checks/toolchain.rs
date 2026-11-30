use std::process::Command;

use crate::report::CheckResult;

/// Verify `rustc` and `cargo` availability and versions.
pub fn check_toolchain() -> Vec<CheckResult> {
    vec![
        check_tool("rustc", "install Rust via https://rustup.rs"),
        check_tool("cargo", "ensure cargo is installed and on PATH"),
    ]
}

fn check_tool(program: &str, hint: &str) -> CheckResult {
    match probe_version(program, &["--version"]) {
        Ok(version) => CheckResult::pass(program, version),
        Err(err) => CheckResult::fail(program, err).with_hint(hint),
    }
}

fn probe_version(program: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("failed to run {}: {}", program, e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            format!("exited with {}", output.status)
        } else {
            stderr
        });
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    first_non_empty_line(&stdout)
        .map(str::to_string)
        .ok_or_else(|| "empty version output".to_string())
}

fn first_non_empty_line(text: &str) -> Option<&str> {
    text.lines().map(str::trim).find(|line| !line.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_first_non_empty_line() {
        assert_eq!(
            first_non_empty_line("\n  rustc 1.84.0 (abc 2025-01-01)\n"),
            Some("rustc 1.84.0 (abc 2025-01-01)")
        );
        assert_eq!(first_non_empty_line("   \n\t "), None);
    }

    #[test]
    fn missing_binary_returns_error() {
        let res = probe_version("definitely_nonexistent_binary_xyz_123", &["--version"]);
        assert!(res.is_err());
    }
}
