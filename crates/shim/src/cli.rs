#![allow(unused_crate_dependencies)]

use std::{
    io::{self, Write as _},
    process::exit,
};

use appporter_shim::shim;

fn main() {
    match shim::run() {
        Ok(code) => exit(code),
        Err(e) => {
            let _ = writeln!(io::stderr(), "Failed to launch: {e}");
            exit(1);
        }
    }
}
