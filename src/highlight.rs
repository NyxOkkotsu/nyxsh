use std::io::{stdout, Write};

pub fn highlight(input: &str) {
    let parts: Vec<&str> = input.split_whitespace().collect();
    if parts.is_empty() {
        print!("{}", input);
        let _ = stdout().flush();
        return;
    }
    let cmd = parts[0];
    if let Some(idx) = input.find(cmd) {
        print!("{}", &input[..idx]);
        print!("\x1b[38;5;121m{}\x1b[0m", cmd);
        print!("{}", &input[idx + cmd.len()..]);
    } else {
        print!("{}", input);
    }
    let _ = stdout().flush();
}

pub fn render_suggestion(suggestion_suffix: &str) {
    print!("\x1b[38;5;244m{}\x1b[0m", suggestion_suffix);
    let _ = stdout().flush();
}