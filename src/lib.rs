pub mod checks;
pub mod report;
pub mod scaffold;

use clap::Parser;

use checks::publish::check_publish;
use checks::toolchain::check_toolchain;
use checks::unsafe_scan::scan_for_unsafe;
use checks::workspace::{check_dependencies, load_metadata};
use report::{CheckResult, DoctorReport};
use scaffold::scaffold_build_script;

/// Command-line arguments for `cargo-doctor`.
#[derive(Debug, Parser)]
#[command(name = "cargo-doctor", version, about = "A Cargo workspace diagnostic tool")]
pub struct DoctorArgs {
    #[arg(short, long)]
    pub path: Option<String>,
    #[arg(long)]
    pub check_unsafe: bool,
    #[arg(long)]
    pub init_build: bool,
}

/// Run all enabled diagnostic checks and return the collected report.
pub fn run_doctor(args: &DoctorArgs) -> DoctorReport {
    let mut report = DoctorReport::new();
    report.extend(check_toolchain());

    let metadata = match load_metadata(args.path.as_deref()) {
        Ok(m) => m,
        Err(err) => {
            report.push(
                CheckResult::fail("Cargo metadata", err)
                    .with_hint("run inside a Cargo workspace or pass --path <dir>"),
            );
            return report;
        }
    };

    let packages = metadata.workspace_packages();
    report.push(CheckResult::pass(
        "Workspace",
        format!(
            "{} ({} package(s))",
            metadata.workspace_root,
            packages.len()
        ),
    ));

    for pkg in packages {
        report.push(check_dependencies(pkg));
        report.push(check_publish(pkg));
        if args.check_unsafe {
            report.push(scan_for_unsafe(pkg));
        }
    }

    if args.init_build {
        report.push(scaffold_build_script(&metadata.workspace_root));
    }

    report
}
