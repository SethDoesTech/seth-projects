use std::fs;
use std::env;

fn main() {
    // No argument passed, default behavior.
   if env::args().count() == 1 {
            println!("This is the default behavior.");
            return;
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