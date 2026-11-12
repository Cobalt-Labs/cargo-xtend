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
        CargoInvocation::Doctor(args) => 
    }
}


