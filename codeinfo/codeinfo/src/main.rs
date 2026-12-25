use std::fs;
use std::env;

fn main() {
    // Get directory and use flag arguments. 
   let directory = env::args().nth(1).unwrap();
   let arg = env::args().nth(2).unwrap();
   let location = env::current_dir().unwrap();
   
    if arg == "--recursive" || arg == "-r" {
    println!("Recursive mode enabled.");
} else {
    println!("Non-recursive mode enabled.");
}
}