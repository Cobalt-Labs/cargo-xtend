use cargo_metadata::{MetadataCommand, Package};
use clap::Parser;
use colored::*;
use std::fs;

#[derive(Debug, Parser)]
#[command(name = "cargo-xtend", bin_name = "cargo")]
pub enum CargoInvocation {
    Doctor(DoctorArgs)
}

#[derive(Debug, Parser)]
pub struct DoctorArgs {
    #[arg(short, long)]
    pub path: Option<String>, 
    #[arg(long)]
    pub check_unsafe: bool, 
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let invocation = CargoInvocation::parse_from(&args);

    match invocation {
        CargoInvocation::Doctor(args) => run_doctor(args),
    }
}

pub fn run_doctor(args: DoctorArgs) {
    println!("{}", "Cargo Doctor: Initializing workspace audit..".cyan().bold());

    let mut cmd = MetadataCommand::new();
    if let Some(path) = args.path {
        cmd.current_dir(path);
    }

    let metadata = match cmd.exec() {
        Ok(m) => m, 
        Err(e) => {
            eprintln!("{} Failed to read cargo metadata: {}", "Error:".red().bold(), e);
            std::process::exit(1);
        }
    };

    println!("Workspace root: {} ", metadata.workspace_root.to_string().yellow());

    let packages = metadata.workspace_packages();
    println!("Found {} packages", packages.len());

    for pkg in packages {
        println!("\n Packages: {}", pkg.name.green().bold());
        check_dependencies(&pkg);

        if args.check_unsafe {
            scan_for_unsafe(pkg);
        }
    }

    println!("\n{}", "Doctor check complete!!".green().bold());
}

pub fn check_dependencies(pkg: &Package) {}

pub fn scan_for_unsafe(pkg: &Package) {}