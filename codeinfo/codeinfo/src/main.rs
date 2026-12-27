use std::{env, fs};
use std::io;
use std::collections::HashMap;
use std::time::Instant;

fn summarize(dir: &str) {
    let start = Instant::now();
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(err) => return eprintln!("Cannot read {dir}: {err}"),
    };

    let mut langs: HashMap<&str, (usize, usize)> = HashMap::new();
    let mut ignored = 0;

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }

        let lang = match path.extension().and_then(|e| e.to_str()) {
            Some("sh" | "bash") => Some("Bash"),
            Some("py") => Some("Python"),
            Some("rs") => Some("Rust"),
            Some("c" | "h") => Some("C"),
            Some("cpp" | "cc" | "hpp") => Some("C++"),
            _ => None,
        };

        match (lang, fs::read(&path)) {
            (Some(lang), Ok(bytes)) => {
                let row = langs.entry(lang).or_default();
                row.0 += 1;
                row.1 += bytes.split_inclusive(|&b| b == b'\n').count();
            }
            _ => ignored += 1,
        }
    }

    let mut rows: Vec<_> = langs.into_iter().collect();
    rows.sort_by(|a, b| b.1.0.cmp(&a.1.0).then(a.0.cmp(b.0)));
    let rule = "-".repeat(32);
    let (mut files, mut lines) = (0, 0);

    println!("Directory: {dir}\n");
    println!("{:<15}{:>5}{:>12}\n{rule}", "Language", "Files", "Lines");
    for (lang, (f, l)) in rows {
        println!("{lang:<15}{f:>5}{l:>12}");
        files += f;
        lines += l;
    }
    println!("{rule}\n{:<15}{files:>5}{lines:>12}\n", "Total");
    println!("Files scanned: {}", files + ignored);
    println!("Files ignored: {ignored}");
    println!("Execution time: {:.3}s", start.elapsed().as_secs_f64());
}

fn main() {
// Declare variable directory and give it the value of any 
// argument following the flag or lack there of. 
let _directory: Vec<String> = env::args().collect();
let _entries = fs::read_dir("/etc").unwrap();
   
// No argument passed, default behavior.
if env::args().count() == 1 {
    summarize(".");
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

     // Directory argument.
    for arg in env::args().skip(1) {
        if !arg.starts_with('-') {
            summarize(&arg);
            return;
        }
    }
}