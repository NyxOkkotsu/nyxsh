use std::io::{stdout, Write};

pub fn highlight(input: &str) {
    let tokens: Vec<&str> = input.split_whitespace().collect();
    if tokens.is_empty() {
        print!("{}", input);
        let _ = stdout().flush();
        return;
    }

    let mut current_idx = 0;
    for (i, token) in tokens.iter().enumerate() {
        let pos = input[current_idx..].find(token).unwrap() + current_idx;
        print!("{}", &input[current_idx..pos]);

        if i == 0 {
            if is_valid_command(token) {
                print!("\x1b[38;5;121m{}\x1b[0m", token);
            } else {
                print!("\x1b[38;5;203m{}\x1b[0m", token);
            }
        } else if token.starts_with('-') {
            print!("\x1b[38;5;218m{}\x1b[0m", token);
        } else if token.starts_with('"') || token.starts_with('\'') {
            print!("\x1b[38;5;185m{}\x1b[0m", token);
        } else {
            print!("\x1b[38;5;153m{}\x1b[0m", token);
        }

        current_idx = pos + token.len();
    }
    print!("{}", &input[current_idx..]);
    let _ = stdout().flush();
}

pub fn render_suggestion(suggestion: &str) {
    print!("\x1b[38;5;244m{}\x1b[0m", suggestion);
    let _ = stdout().flush();
}

fn is_valid_command(cmd: &str) -> bool {
    if ["cd", "exit", "echo", "pwd", "nyxsh-plugin"].contains(&cmd) {
        return true;
    }
    if let Ok(paths) = std::env::var("PATH") {
        for path in std::env::split_paths(&paths) {
            if path.join(cmd).exists() {
                return true;
            }
        }
    }
    false
}