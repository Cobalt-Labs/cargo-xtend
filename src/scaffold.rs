use camino::Utf8Path;
use std::fs;

use crate::report::CheckResult;

/// Create a minimal `build.rs` in the workspace root if one does not exist.
pub fn scaffold_build_script(root: &Utf8Path) -> CheckResult {
    let build_rs_path = root.join("build.rs");
    if build_rs_path.exists() {
        return CheckResult::pass(
            "Build script",
            format!("already exists at {}", build_rs_path),
        );
    }

    let template = "fn main() {}\n";
    match fs::write(&build_rs_path, template) {
        Ok(()) => CheckResult::pass(
            "Build script",
            format!("generated {}", build_rs_path),
        ),
        Err(e) => CheckResult::fail(
            "Build script",
            format!("failed to write {}: {}", build_rs_path, e),
        ),
    }
}
