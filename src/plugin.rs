use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;

pub struct PluginManager;

impl PluginManager {
    fn find_plugin_entry(dir: &std::path::Path, plugin_name: &str) -> Option<PathBuf> {
        let p1 = dir.join(format!("{}.plugin.zsh", plugin_name));
        if p1.is_file() { return Some(p1); }

        let p2 = dir.join(format!("{}.zsh", plugin_name));
        if p2.is_file() { return Some(p2); }

        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.filter_map(Result::ok) {
                let path = entry.path();
                if path.is_file() {
                    if let Some(filename) = path.file_name().and_then(|f| f.to_str()) {
                        if filename.ends_with(".plugin.zsh") {
                            return Some(path);
                        }
                    }
                }
            }
        }

        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.filter_map(Result::ok) {
                let path = entry.path();
                if path.is_file() {
                    if let Some(filename) = path.file_name().and_then(|f| f.to_str()) {
                        if filename.ends_with(".zsh") && !filename.contains("test") && !filename.contains("install") {
                            return Some(path);
                        }
                    }
                }
            }
        }

        let p3 = dir.join(format!("{}.sh", plugin_name));
        if p3.is_file() { return Some(p3); }

        None
    }

    pub fn regenerate_load_script() {
        let mut path = dirs::config_dir().unwrap_or_else(PathBuf::new);
        path.push("nyxsh");
        let _ = fs::create_dir_all(&path);
        
        let mut load_script_path = path.clone();
        load_script_path.push("load_plugins.zsh");

        path.push("plugins");
        let _ = fs::create_dir_all(&path);

        if let Ok(mut file) = File::create(load_script_path) {
            if let Ok(entries) = fs::read_dir(&path) {
                for entry in entries.filter_map(Result::ok) {
                    if entry.path().is_dir() {
                        if let Some(plugin_name) = entry.file_name().to_str() {
                            if let Some(entry_file) = Self::find_plugin_entry(&entry.path(), plugin_name) {
                                let _ = writeln!(file, "source \"{}\"", entry_file.to_str().unwrap_or(""));
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn search(query: &str) {
        println!("\x1b[38;5;212m✧ Searching OhMyZsh Wiki & GitHub for '{}'... ✧\x1b[0m", query);
        let wiki_url = "https://github.com/ohmyzsh/ohmyzsh/wiki/Plugins";
        let output = Command::new("curl")
            .args(["-s", "-L", "-H", "User-Agent: Mozilla/5.0", wiki_url])
            .output();

        let mut results = Vec::new();
        let query_lower = query.to_lowercase();

        if let Ok(out) = output {
            let html = String::from_utf8_lossy(&out.stdout);
            for line in html.lines() {
                if line.to_lowercase().contains(&query_lower) && line.contains("href=\"https://github.com/") {
                    if let Some(start) = line.find("href=\"") {
                        let rest = &line[start + 6..];
                        if let Some(end) = rest.find('"') {
                            let link = &rest[..end];
                            let name = link.split('/').last().unwrap_or("").trim();
                            if !name.is_empty() && name.to_lowercase().contains(&query_lower) && !name.contains('#') && !name.contains('.') && !name.contains('?') {
                                let full_url = if link.starts_with('/') { format!("https://github.com{}", link) } else { link.to_string() };
                                if !results.contains(&name.to_string()) && results.len() < 5 {
                                    results.push(name.to_string());
                                    println!("\x1b[38;5;153m• {}\x1b[0m -> \x1b[38;5;147m{}\x1b[0m", name, full_url);
                                }
                            }
                        }
                    }
                }
            }
        }

        if results.len() < 5 {
            let api_url = format!("https://api.github.com/search/repositories?q={}+topic:zsh-plugin", query);
            let api_out = Command::new("curl")
                .args(["-s", "-H", "User-Agent: nyxsh", &api_url])
                .output();
            if let Ok(a_out) = api_out {
                let res = String::from_utf8_lossy(&a_out.stdout);
                let mut api_search = &res[..];
                while let Some(pos) = api_search.find("\"full_name\":") {
                    if let Some(start_offset) = api_search[pos..].find("\": \"") {
                        let s = pos + start_offset + 4;
                        if let Some(e) = api_search[s..].find('"') {
                            let full_name = api_search[s..s+e].to_string();
                            let name = full_name.split('/').last().unwrap_or(&full_name).to_string();
                            if name.to_lowercase().contains(&query_lower) && !results.contains(&name) && results.len() < 5 {
                                results.push(name.clone());
                                println!("\x1b[38;5;153m• {}\x1b[0m -> \x1b[38;5;147mhttps://github.com/{}\x1b[0m", name, full_name);
                            }
                            api_search = &api_search[s+e..];
                            continue;
                        }
                    }
                    api_search = &api_search[pos+12..];
                }
            }
        }

        if results.is_empty() {
            println!("\x1b[38;5;203mNo plugins found matching that query.\x1b[0m");
        }
    }

    pub fn install(query: &str) {
        let mut path = dirs::config_dir().unwrap_or_else(PathBuf::new);
        path.push("nyxsh");
        path.push("plugins");
        let _ = fs::create_dir_all(&path);

        let plugin_name = query.split('/').last().unwrap_or(query);
        path.push(plugin_name);

        if path.exists() {
            println!("\x1b[38;5;203mPlugin '{}' is already installed!\x1b[0m", plugin_name);
            return;
        }

        let mut url = String::new();
        if query.contains('/') {
            url = format!("https://github.com/{}", query);
        } else {
            let wiki_url = "https://github.com/ohmyzsh/ohmyzsh/wiki/Plugins";
            let wiki_out = Command::new("curl")
                .args(["-s", "-L", "-H", "User-Agent: Mozilla/5.0", wiki_url])
                .output();
            
            if let Ok(w_out) = wiki_out {
                let html = String::from_utf8_lossy(&w_out.stdout);
                let query_lower = query.to_lowercase();
                for line in html.lines() {
                    if line.to_lowercase().contains(&query_lower) && line.contains("href=\"https://github.com/") {
                        if let Some(start) = line.find("href=\"") {
                            let rest = &line[start + 6..];
                            if let Some(end) = rest.find('"') {
                                let link = &rest[..end];
                                let name = link.split('/').last().unwrap_or("").trim().to_lowercase();
                                if name == query_lower || link.ends_with(&format!("/plugins/{}", query)) {
                                    url = if link.starts_with('/') { format!("https://github.com{}", link) } else { link.to_string() };
                                    break;
                                }
                            }
                        }
                    }
                }
            }

            if url.is_empty() {
                let api_url = format!("https://api.github.com/search/repositories?q={}+topic:zsh-plugin", query);
                let api_out = Command::new("curl")
                    .args(["-s", "-H", "User-Agent: nyxsh", &api_url])
                    .output();
                if let Ok(a_out) = api_out {
                    let res = String::from_utf8_lossy(&a_out.stdout);
                    if let Some(pos) = res.find("\"full_name\":") {
                        if let Some(start) = res[pos..].find("\": \"") {
                            let s = pos + start + 4;
                            if let Some(e) = res[s..].find('"') {
                                url = format!("https://github.com/{}", &res[s..s+e]);
                            }
                        }
                    }
                }
            }

            if url.is_empty() {
                url = format!("https://github.com/zsh-users/{}", query);
            }
        }

        let target_dir = path.to_str().unwrap();

        let status = if url.contains("/plugins/") || url.contains("/tree/master/plugins") || url.contains("/tree/main/plugins") {
            println!("\x1b[38;5;121mExtracting OhMyZsh core plugin '{}' via Sparse Checkout...\x1b[0m", plugin_name);
            let _ = fs::create_dir_all(target_dir);
            let script = format!(
                "cd \"{}\" && git init && git remote add origin https://github.com/ohmyzsh/ohmyzsh.git && \
                 git config core.sparseCheckout true && echo \"plugins/{}/*\" >> .git/info/sparse-checkout && \
                 git pull --depth=1 origin master && mv plugins/{}/* . && rm -rf plugins .git",
                target_dir, plugin_name, plugin_name
            );
            Command::new("zsh").args(["-c", &script]).status()
        } else {
            println!("\x1b[38;5;121mCloning standalone repository from {}...\x1b[0m", url);
            Command::new("git")
                .args(["clone", "--depth", "1", &url, target_dir])
                .status()
        };

        if let Ok(s) = status {
            if s.success() {
                Self::regenerate_load_script();
                println!("\x1b[38;5;121mPlugin '{}' successfully installed!\x1b[0m", plugin_name);
            } else {
                let _ = fs::remove_dir_all(&path);
                println!("\x1b[38;5;203mFailed to download plugin. Check package availability or use format: owner/repo\x1b[0m");
            }
        }
    }

    pub fn remove(query: &str) {
        let mut path = dirs::config_dir().unwrap_or_else(PathBuf::new);
        path.push("nyxsh");
        path.push("plugins");
        path.push(query);

        if path.exists() {
            let _ = fs::remove_dir_all(path);
            Self::regenerate_load_script();
            println!("\x1b[38;5;121mPlugin '{}' successfully removed.\x1b[0m", query);
        } else {
            println!("\x1b[38;5;203mPlugin '{}' not found.\x1b[0m", query);
        }
    }
}