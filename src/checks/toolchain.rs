use std::process::Command;

use crate::report::CheckResult;

const RECOMMENDED_COMPONENTS: &[&str] = &["clippy", "rustfmt", "rust-analyzer"];

/// Verify `rustc`, `cargo`, `rustup`, and recommended toolchain components.
pub fn check_toolchain() -> Vec<CheckResult> {
    let mut results = vec![
        check_tool("rustc", "install Rust via https://rustup.rs"),
        check_tool("cargo", "ensure cargo is installed and on PATH"),
    ];

    match run_cmd("rustup", &["show", "active-toolchain"]) {
        Ok(out) => {
            let active = first_non_empty_line(&out).unwrap_or("unknown");
            results.push(CheckResult::pass("rustup", active));
            results.push(check_components());
        }
        Err(err) => {
            results.push(
                CheckResult::warn("rustup", err)
                    .with_hint("install rustup via https://rustup.rs to manage toolchains"),
            );
        }
    }

    results
}

fn check_tool(program: &str, hint: &str) -> CheckResult {
    match run_cmd(program, &["--version"])
        .and_then(|out| first_non_empty_line(&out).map(str::to_string).ok_or_else(|| "empty version output".to_string()))
    {
        Ok(version) => CheckResult::pass(program, version),
        Err(err) => CheckResult::fail(program, err).with_hint(hint),
    }
}

fn check_components() -> CheckResult {
    let out = match run_cmd("rustup", &["component", "list", "--installed"]) {
        Ok(out) => out,
        Err(err) => {
            return CheckResult::warn("Components", err)
                .with_hint("run `rustup component list --installed` to inspect components");
        }
    };

    let missing = find_missing_components(&out, RECOMMENDED_COMPONENTS);
    if missing.is_empty() {
        CheckResult::pass("Components", RECOMMENDED_COMPONENTS.join(", "))
    } else {
        CheckResult::warn("Components", format!("missing {}", missing.join(", ")))
            .with_hint(format!("rustup component add {}", missing.join(" ")))
    }
}

fn find_missing_components<'a>(installed_output: &str, required: &[&'a str]) -> Vec<&'a str> {
    let installed: Vec<&str> = installed_output
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();

    required
        .iter()
        .copied()
        .filter(|&name| {
            let prefix = format!("{}-", name);
            !installed
                .iter()
                .any(|entry| *entry == name || entry.starts_with(&prefix))
        })
        .collect()
}

fn run_cmd(program: &str, args: &[&str]) -> Result<String, String> {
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

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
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
        let res = run_cmd("definitely_nonexistent_binary_xyz_123", &["--version"]);
        assert!(res.is_err());
    }

    #[test]
    fn detects_missing_components() {
        let output = "\
cargo-x86_64-pc-windows-msvc
clippy-x86_64-pc-windows-msvc
rustc-x86_64-pc-windows-msvc
rustfmt-x86_64-pc-windows-msvc
";
        assert_eq!(
            find_missing_components(output, RECOMMENDED_COMPONENTS),
            vec!["rust-analyzer"]
        );
    }

    #[test]
    fn all_components_present() {
        let output = "\
clippy-x86_64-pc-windows-msvc
rust-analyzer-x86_64-pc-windows-msvc
rustfmt-x86_64-pc-windows-msvc
";
        assert!(find_missing_components(output, RECOMMENDED_COMPONENTS).is_empty());
    }
}
