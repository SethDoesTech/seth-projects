use std::fs;
use std::io;
use std::env;

fn main() {
// Declare variable directory and give it the value of any 
// argument following the flag or lack there of. 
let _directory: Vec<String> = env::args().collect();
let _entries = fs::read_dir("/etc").unwrap();
   
    // No argument passed, default behavior.
   if env::args().count() == 1 {
            for entry in fs::read_dir("."){
                println!("Files scanned: {:?}", fs::read_dir("."));
            }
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