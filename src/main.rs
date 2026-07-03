use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, Clear, ClearType},
};
use std::io::{stdout, BufRead, Write};
use std::process::Command;

mod completion;
mod highlight;
mod history;
mod plugin;
mod prompt;

fn run_command(trimmed: &str, current_dir: &mut std::path::PathBuf, last_status: &mut i32) -> bool {
    let parts: Vec<&str> = trimmed.split_whitespace().collect();
    if parts.is_empty() {
        return true;
    }

    if parts[0] == "nyxsh-plugin" {
        if parts.len() > 2 {
            match parts[1] {
                "--search" => plugin::PluginManager::search(parts[2]),
                "--install" => plugin::PluginManager::install(parts[2]),
                "--remove" => plugin::PluginManager::remove(parts[2]),
                _ => eprintln!("Usage: nyxsh-plugin [--search | --install | --remove] <query>"),
            }
        } else {
            eprintln!("Usage: nyxsh-plugin [--search | --install | --remove] <query>");
        }
        return true;
    }

    match parts[0] {
        "exit" => return false,
        "cd" => {
            let target = parts.get(1).map(|s| *s).unwrap_or("~");
            let target_path = if target == "~" {
                dirs::home_dir().unwrap_or(current_dir.clone())
            } else {
                current_dir.join(target)
            };
            if std::env::set_current_dir(&target_path).is_ok() {
                if let Ok(new_dir) = std::env::current_dir() {
                    *current_dir = new_dir;
                }
                *last_status = 0;
            } else {
                eprintln!("nyxsh: cd: no such file or directory: {}", target);
                *last_status = 1;
            }
        }
        _ => {
            let mut load_script = dirs::config_dir().unwrap_or_else(std::path::PathBuf::new);
            load_script.push("nyxsh");
            load_script.push("load_plugins.zsh");

            let zsh_command = format!(
                "cd \"{}\"; [ -f ~/.nyxshrc ] && source ~/.nyxshrc; [ -f \"{}\" ] && source \"{}\"; {}",
                current_dir.to_str().unwrap_or("."),
                load_script.to_str().unwrap_or(""),
                load_script.to_str().unwrap_or(""),
                trimmed
            );

            let output = Command::new("zsh")
                .args(["-c", &zsh_command])
                .status();

            match output {
                Ok(status) => {
                    *last_status = status.code().unwrap_or(0);
                }
                Err(_) => {
                    eprintln!("nyxsh: execution error via zsh bridge");
                    *last_status = 1;
                }
            }
        }
    }
    true
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 {
        if args[1] == "--version" || args[1] == "-v" {
            println!("nyxsh 1.0.0");
        } else if args[1] == "-c" && args.len() > 2 {
            let mut load_script = dirs::config_dir().unwrap_or_else(std::path::PathBuf::new);
            load_script.push("nyxsh");
            load_script.push("load_plugins.zsh");
            let zsh_command = format!(
                "[ -f ~/.nyxshrc ] && source ~/.nyxshrc; [ -f \"{}\" ] && source \"{}\"; {}",
                load_script.to_str().unwrap_or(""),
                load_script.to_str().unwrap_or(""),
                args[2]
            );
            let _ = Command::new("zsh").args(["-c", &zsh_command]).status();
        }
        return Ok(());
    }

    std::env::set_var("SHELL", "/usr/local/bin/nyxsh");
    plugin::PluginManager::regenerate_load_script();

    let mut history = history::History::load();
    let mut current_dir = std::env::current_dir()?;
    let mut last_status = 0;
    let mut config = prompt::PromptConfig::default();

    if let Some(home) = dirs::home_dir() {
        let rc_path = home.join(".nyxshrc");
        if rc_path.exists() {
            if let Ok(file) = std::fs::File::open(rc_path) {
                let reader = std::io::BufReader::new(file);
                for line in reader.lines().filter_map(Result::ok) {
                    let trimmed = line.trim();
                    if trimmed.is_empty() || trimmed.starts_with('#') {
                        continue;
                    }
                    if trimmed.contains('=') {
                        let parts: Vec<&str> = trimmed.splitn(2, '=').collect();
                        let key = parts[0].trim();
                        let val = parts[1].trim().trim_matches('"');
                        match key {
                            "user_color" => config.user_color = val.to_string(),
                            "host_color" => config.host_color = val.to_string(),
                            "dir_color" => config.dir_color = val.to_string(),
                            "git_color" => config.git_color = val.to_string(),
                            "success_color" => config.success_color = val.to_string(),
                            "error_color" => config.error_color = val.to_string(),
                            "decoration_color" => config.decoration_color = val.to_string(),
                            "prefix_symbol" => config.prefix_symbol = val.to_string(),
                            "prompt_symbol" => config.prompt_symbol = val.to_string(),
                            "show_git" => config.show_git = val == "true",
                            _ => {}
                        }
                        continue;
                    }
                }
            }
        }
    }

    loop {
        prompt::render(&current_dir, last_status, &config);
        let mut input = String::new();
        let mut cursor_pos = 0;
        enable_raw_mode()?;

        let mut history_index = history.len();
        let mut saved_input = String::new();

        loop {
            if event::poll(std::time::Duration::from_millis(50))? {
                if let Event::Key(key_event) = event::read()? {
                    match key_event.code {
                        KeyCode::Enter => {
                            print!("\r\n");
                            stdout().flush()?;
                            break;
                        }
                        KeyCode::Char(c) => {
                            if key_event.modifiers.contains(KeyModifiers::CONTROL) && c == 'c' {
                                input.clear();
                                print!("\r\n");
                                stdout().flush()?;
                                break;
                            }
                            input.insert(cursor_pos, c);
                            cursor_pos += 1;
                        }
                        KeyCode::Backspace => {
                            if cursor_pos > 0 {
                                cursor_pos -= 1;
                                input.remove(cursor_pos);
                            }
                        }
                        KeyCode::Left => {
                            if cursor_pos > 0 {
                                cursor_pos -= 1;
                            }
                        }
                        KeyCode::Right => {
                            if cursor_pos < input.len() {
                                cursor_pos += 1;
                            } else if let Some(suggestion) = history.suggest(&input) {
                                input = suggestion;
                                cursor_pos = input.len();
                            }
                        }
                        KeyCode::Up => {
                            if history.len() > 0 && history_index > 0 {
                                if history_index == history.len() {
                                    saved_input = input.clone();
                                }
                                history_index -= 1;
                                if let Some(cmd) = history.get(history_index) {
                                    input = cmd.clone();
                                    cursor_pos = input.len();
                                }
                            }
                        }
                        KeyCode::Down => {
                            if history_index < history.len() {
                                history_index += 1;
                                if history_index == history.len() {
                                    input = saved_input.clone();
                                } else if let Some(cmd) = history.get(history_index) {
                                    input = cmd.clone();
                                }
                                cursor_pos = input.len();
                            }
                        }
                        KeyCode::Tab => {
                            if let Some(completed) = completion::complete(&input, &current_dir) {
                                input = completed;
                                cursor_pos = input.len();
                            }
                        }
                        _ => {}
                    }

                    print!("\r");
                    prompt::render(&current_dir, last_status, &config);
                    highlight::highlight(&input);

                    let mut total_len = input.len();

                    if cursor_pos == input.len() {
                        if let Some(suggestion) = history.suggest(&input) {
                            highlight::render_suggestion(&suggestion[input.len()..]);
                            total_len = suggestion.len();
                        }
                    }

                    execute!(stdout(), Clear(ClearType::UntilNewLine))?;

                    let move_left = total_len - cursor_pos;
                    if move_left > 0 {
                        execute!(stdout(), cursor::MoveLeft(move_left as u16))?;
                    }
                    stdout().flush()?;
                }
            }
        }

        disable_raw_mode()?;
        let trimmed = input.trim();
        if trimmed.is_empty() {
            continue;
        }

        history.add(trimmed.to_string());

        if !run_command(trimmed, &mut current_dir, &mut last_status) {
            break;
        }
    }
    Ok(())
}