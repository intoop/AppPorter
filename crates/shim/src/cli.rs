#![allow(unused_crate_dependencies)]

use std::{
    io::{self, Write as _},
    process::exit,
};

use appporter_shim::shim;

fn main() {
    if let Err(e) = shim::run() {
        let _ = writeln!(io::stderr(), "Failed to launch: {e}");
        exit(1);
    }
}
