use std::{env, fs};
use std::collections::HashMap;
use std::time::Instant;
use std::path::PathBuf;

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

        let Some(lang) = lang else {
            ignored += 1;
            continue;
        };

        match fs::read(&path) {
            Ok(bytes) => {
                let row = langs.entry(lang).or_default();
                row.0 += 1;
                row.1 += bytes.split_inclusive(|&b| b == b'\n').count();
            }
            Err(_) => ignored += 1,
        }
    }

    let mut rows: Vec<_> = langs.into_iter().collect();
    rows.sort_by(|a, b| b.1.0.cmp(&a.1.0).then(a.0.cmp(b.0)));
    let rule = "-".repeat(32);
    let (mut files, mut lines) = (0, 0);

    let full = fs::canonicalize(dir).unwrap_or(PathBuf::from(dir));
    println!("Directory: {}\n", full.display());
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

fn summarize_recursive(dir: &str) {
    let start = Instant::now();
    if let Err(err) = fs::read_dir(dir) {
        return eprintln!("Cannot read {dir}: {err}");
    }

    let mut langs: HashMap<&str, (usize, usize)> = HashMap::new();
    let mut ignored = 0;
    let mut folders = vec![PathBuf::from(dir)]; // the to-do list

    // Take one folder off the list until none are left
    while let Some(folder) = folders.pop() {
        let entries = match fs::read_dir(&folder) {
            Ok(entries) => entries,
            Err(err) => {
                eprintln!("Skipped {}: {err}", folder.display());
                continue;
            }
        };

        for entry in entries.flatten() {
            let path = entry.path();

            if path.is_dir() {
                // Skip shortcuts (symlinks), Git data and build output
                if !path.is_symlink() && !path.ends_with(".git") && !path.ends_with("target") {
                    folders.push(path);
                }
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
    }

    let mut rows: Vec<_> = langs.into_iter().collect();
    rows.sort_by(|a, b| b.1.0.cmp(&a.1.0).then(a.0.cmp(b.0)));
    let rule = "-".repeat(32);
    let (mut files, mut lines) = (0, 0);

    let full = fs::canonicalize(dir).unwrap_or(PathBuf::from(dir));
    println!("Directory: {}\n", full.display());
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
    // No argument passed, default behavior.
    if env::args().count() == 1 {
        summarize(".");
        return;
    }

    // Recursive mode.
for arg in env::args().skip(1) {
    if arg == "--recursive" || arg == "-r" {
        let mut dir = String::from(".");
        for other in env::args().skip(1) {
            if !other.starts_with('-') {
                dir = other;
            }
        }
        summarize_recursive(&dir);
        return;
    }
}
    // Help flag block.
   for arg in env::args().skip(1) {
        if arg == "--help" || arg == "-h"{
            println!("Usage: codeinfo [-r] [directory]");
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
