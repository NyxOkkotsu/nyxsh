use std::path::Path;

pub fn complete(input: &str, current_dir: &Path) -> Option<String> {
    let parts: Vec<&str> = input.split_whitespace().collect();
    if parts.is_empty() {
        return None;
    }

    let last_token = if input.ends_with(' ') { "" } else { parts.last().unwrap_or(&"") };
    let entries = std::fs::read_dir(current_dir).ok()?;
    
    for entry in entries.filter_map(Result::ok) {
        let name = entry.file_name().into_string().ok()?;
        if name.starts_with(last_token) && name != *last_token {
            let mut base = input.to_string();
            if !last_token.is_empty() {
                base.truncate(base.len() - last_token.len());
            }
            return Some(format!("{}{}", base, name));
        }
    }
    None
}