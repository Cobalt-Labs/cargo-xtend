use clap::Parser;
use colored::Colorize;
use std::process::ExitCode;

use cargo_xtend::{DoctorArgs, run_doctor};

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
    println!("{}", "Cargo Doctor".cyan().bold());

    let report = run_doctor(&parsed);
    report.print();

    if report.has_failures() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
