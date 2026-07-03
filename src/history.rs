use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;

pub struct History {
    items: Vec<String>,
    path: PathBuf,
}

impl History {
    pub fn load() -> Self {
        let mut path = dirs::config_dir().unwrap_or_else(PathBuf::new);
        path.push("nyxsh");
        let _ = fs::create_dir_all(&path);
        path.push("history");

        let mut items = Vec::new();
        if let Ok(file) = fs::File::open(&path) {
            let reader = BufReader::new(file);
            for line in reader.lines().filter_map(Result::ok) {
                if !line.trim().is_empty() {
                    items.push(line);
                }
            }
        }

        History { items, path }
    }

    pub fn add(&mut self, cmd: String) {
        if cmd.trim().is_empty() {
            return;
        }
        if self.items.last() != Some(&cmd) {
            self.items.push(cmd.clone());
            if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&self.path) {
                let _ = writeln!(file, "{}", cmd);
            }
        }
    }

    pub fn suggest(&self, prefix: &str) -> Option<String> {
        if prefix.is_empty() {
            return None;
        }
        for item in self.items.iter().rev() {
            if item.starts_with(prefix) && item != prefix {
                return Some(item.clone());
            }
        }
        None
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn get(&self, index: usize) -> Option<&String> {
        self.items.get(index)
    }
}