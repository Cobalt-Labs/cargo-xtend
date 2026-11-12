use cargo_metadata::{MetadataCommand, Package};
use clap::Parser;
use colored::*;
use std::fs;

#[derive(Debug, Parser)]
#[command(name = "cargo-doctor", version, about = "A custom Cargo build-tool extension")]
pub struct DoctorArgs {
    #[arg(short, long)]
    pub path: Option<String>,
    #[arg(long)]
    pub check_unsafe: bool,
    #[arg(long)]
    pub init_build: bool,
    #[arg(trailing_var_arg = true, allow_hyphen_values = true, hide = true)]
    pub _rest: Vec<String>,
}

fn main() {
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

    let args = DoctorArgs::parse_from(args);
    run_doctor(&args);
}

pub fn run_doctor(args: &DoctorArgs) {
    println!(
        "{}",
        "Cargo Doctor: Initializing workspace audit..".cyan().bold()
    );

    let mut cmd = MetadataCommand::new();
    if let Some(path) = &args.path {
        cmd.current_dir(path);
    }

    let metadata = match cmd.exec() {
        Ok(m) => m,
        Err(e) => {
            eprintln!(
                "{} Failed to read cargo metadata: {}",
                "Error:".red().bold(),
                e
            );
            std::process::exit(1);
        }
    };

    println!(
        "Workspace root: {} ",
        metadata.workspace_root.to_string().yellow()
    );

    let packages = metadata.workspace_packages();
    println!("Found {} packages", packages.len());

    for pkg in packages {
        println!("\n Packages: {}", pkg.name.green().bold());
        check_dependencies(&pkg);

        if args.check_unsafe {
            scan_for_unsafe(pkg);
        }
    }

    if args.init_build {
        scaffold_build_script(&metadata.workspace_root);
    }

    println!("\n{}", "Doctor check complete!!".green().bold());
}

pub fn check_dependencies(pkg: &Package) {
    let heavy_crates = ["tokio", "reqwest", "rusqlite"];
    for depn in &pkg.dependencies {
        if heavy_crates.contains(&&depn.name.as_str()) {
            println!("\n Heavy dependency detected!! {}", depn.name.yellow());
        }
    }
}

pub fn scan_for_unsafe(pkg: &Package) {
    let src_dir = pkg.manifest_path.parent().unwrap().join("src");
    if !src_dir.exists() {
        return;
    }

    println!("Scanning for unsafe blocks...");
    let mut unsafe_count = 0;

    if let Ok(entires) = fs::read_dir(src_dir) {
        for entry in entires.flatten() {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("rs") {
                if let Ok(content) = fs::read_to_string(&path) {
                    if content.contains("unsafe {") || content.contains("unsafe fn") {
                        unsafe_count += 1;
                        println!(
                            "Found unsafe in: {}",
                            path.file_name().unwrap().to_string_lossy().red()
                        );
                    }
                }
            }
        }
        if unsafe_count == 0 {
            println!("No unsafe blocks found!");
        }
    }
}

pub fn scaffold_build_script(root: &camino::Utf8Path) {
    let build_rs_path = root.join("build.rs");
    if build_rs_path.exists() {
        println!("{} build.rs already exists.", "Notice:".yellow());
        return;
    }
    let template = r#"fn main() {}"#;
    if fs::write(&build_rs_path, template).is_ok() {
        println!("{} Generated build.rs at {}", "Success:".green(), build_rs_path);
    }
}