use cargo_metadata::{Metadata, MetadataCommand, Package};

use crate::report::CheckResult;

const HEAVY_CRATES: &[&str] = &["tokio", "reqwest", "rusqlite"];

/// Load Cargo metadata for the given directory, or the current directory if `None`.
pub fn load_metadata(path: Option<&str>) -> Result<Metadata, String> {
    let mut cmd = MetadataCommand::new();
    if let Some(dir) = path {
        cmd.current_dir(dir);
    }

    cmd.exec().map_err(|e| e.to_string())
}

/// Check a workspace package for known heavy dependencies.
pub fn check_dependencies(pkg: &Package) -> CheckResult {
    let mut heavy: Vec<String> = Vec::new();

    for dep in &pkg.dependencies {
        if HEAVY_CRATES.contains(&dep.name.as_str()) && !heavy.contains(&dep.name) {
            heavy.push(dep.name.clone());
        }
    }

    if heavy.is_empty() {
        CheckResult::pass(
            format!("Dependencies ({})", pkg.name),
            format!("{} dependencies checked", pkg.dependencies.len()),
        )
    } else {
        let details = heavy
            .into_iter()
            .map(|name| format!("heavy crate: {}", name))
            .collect();

        CheckResult::warn(
            format!("Dependencies ({})", pkg.name),
            "heavy dependencies detected",
        )
        .with_details(details)
        .with_hint("review feature flags or optional dependencies to reduce compile times")
    }
}
