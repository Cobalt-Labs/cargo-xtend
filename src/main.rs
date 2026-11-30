mod checks;
mod report;
mod scaffold;

use clap::Parser;
use colored::Colorize;
use std::process::ExitCode;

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

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if matches!(
        args.first().map(String::as_str),
        Some("doctor") | Some("xtend")
    ) {
        args.remove(0);
    }

    if let Some(pos) = args.iter().position(|a| a == "--") {
        args.remove(pos);
    }

    let parsed = DoctorArgs::parse_from(std::iter::once("cargo-doctor".to_string()).chain(args));
    let report = run_doctor(&parsed);
    report.print();

    if report.has_failures() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// Run all enabled diagnostic checks and return the collected report.
pub fn run_doctor(args: &DoctorArgs) -> DoctorReport {
    println!("{}", "Cargo Doctor".cyan().bold());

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
        if args.check_unsafe {
            report.push(scan_for_unsafe(pkg));
        }
    }

    if args.init_build {
        report.push(scaffold_build_script(&metadata.workspace_root));
    }

    report
}
