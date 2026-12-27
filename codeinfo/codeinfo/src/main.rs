use std::{env, fs};
use std::io;
use std::collections::HashMap;
use std::time::Instant;

fn main() {
// Declare variable directory and give it the value of any 
// argument following the flag or lack there of. 
let _directory: Vec<String> = env::args().collect();
let _entries = fs::read_dir("/etc").unwrap();
   
    // No argument passed, default behavior.
   if env::args().count() == 1 {
    let mut count = 0;

    for entry in fs::read_dir(".").unwrap() {
        let path = entry.unwrap().path();

        if path.is_file() {
            println!("{}", path.display());
            count += 1;
        }
    }

    println!("Files scanned: {}", count);
}
    // Recursive mode.
     for arg in env::args().skip(1) {
        if arg == "--recursive" || arg == "-r"{
            println!("This is recursive mode.");
            return;
        }
    }
    // Help flag block.
   for arg in env::args().skip(1) {
        if arg == "--help" || arg == "-h"{
            println!("Usage: codeinfo <directory> ");
            return;
        }
    }
    
}