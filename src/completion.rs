use std::env;
use std::fs;
use std::path::Path;

pub fn get_completions(input: &str, current_dir: &Path) -> Vec<String> {
    let mut matches = Vec::new();
    let words: Vec<&str> = input.split_whitespace().collect();
    let is_command = words.len() <= 1 && !input.ends_with(' ');
    let current_word = if input.ends_with(' ') {
        ""
    } else {
        words.last().unwrap_or(&"")
    };
    if is_command {
        if let Ok(path_var) = env::var("PATH") {
            for dir in env::split_paths(&path_var) {
                if let Ok(entries) = fs::read_dir(dir) {
                    for entry in entries.filter_map(Result::ok) {
                        if let Some(name) = entry.file_name().to_str() {
                            if name.starts_with(current_word) && !matches.contains(&name.to_string()) {
                                matches.push(name.to_string());
                            }
                        }
                    }
                }
            }
        }
        let builtins = vec!["cd", "exit", "nyxsh-plugin"];
        for b in builtins {
            if b.starts_with(current_word) && !matches.contains(&b.to_string()) {
                matches.push(b.to_string());
            }
        }
    } else {
        if let Ok(entries) = fs::read_dir(current_dir) {
            for entry in entries.filter_map(Result::ok) {
                if let Some(name) = entry.file_name().to_str() {
                    if name.starts_with(current_word) {
                        let mut complete_name = name.to_string();
                        if entry.path().is_dir() {
                            complete_name.push('/');
                        }
                        if !matches.contains(&complete_name) {
                            matches.push(complete_name);
                        }
                    }
                }
            }
        }
    }
    matches.sort();
    matches.dedup();
    matches
}