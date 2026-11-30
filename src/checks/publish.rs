use cargo_metadata::Package;

use crate::report::CheckResult;

/// Audit a package's `Cargo.toml` metadata for crates.io publishing readiness.
pub fn check_publish(pkg: &Package) -> CheckResult {
    let label = format!("Publish ({})", pkg.name);

    if pkg.publish.as_ref().is_some_and(Vec::is_empty) {
        return CheckResult::pass(label, "publish = false (skipped)");
    }

    let pkg_dir = pkg.manifest_path.parent();
    let mut missing_required = Vec::new();
    let mut missing_recommended = Vec::new();

    if pkg.description.as_deref().is_none_or(|s| s.trim().is_empty()) {
        missing_required.push("description");
    }

    if pkg.license.is_none() && pkg.license_file.is_none() {
        missing_required.push("license or license-file");
    }

    if pkg.repository.is_none() {
        missing_recommended.push("repository");
    }

    match (&pkg.readme, pkg_dir) {
        (None, _) => missing_recommended.push("readme"),
        (Some(readme), Some(dir)) if !dir.join(readme).exists() => {
            missing_recommended.push("readme file missing on disk");
        }
        _ => {}
    }

    if pkg.keywords.is_empty() {
        missing_recommended.push("keywords");
    }

    if pkg.categories.is_empty() {
        missing_recommended.push("categories");
    }

    if !missing_required.is_empty() {
        let mut details = Vec::new();
        if !missing_recommended.is_empty() {
            details.push(format!("recommended: {}", missing_recommended.join(", ")));
        }
        return CheckResult::fail(
            label,
            format!("missing required: {}", missing_required.join(", ")),
        )
        .with_details(details)
        .with_hint("add required fields to Cargo.toml before running `cargo publish`");
    }

    if !missing_recommended.is_empty() {
        return CheckResult::warn(
            label,
            format!("missing recommended: {}", missing_recommended.join(", ")),
        )
        .with_hint("add recommended metadata in Cargo.toml for crates.io");
    }

    CheckResult::pass(label, "crates.io metadata ready")
}
