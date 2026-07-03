# nyxsh

nyxsh is a modern shell born because someone thought, "What if we took Zsh's massive ecosystem and wrapped it in Rust's blazing-fast, cozy interface?" It runs on a hybrid Zsh Bridge Execution Engine. This means Zsh does all the actual heavy lifting and script execution behind the scenes, while Rust sits in the front row handling the UI, syntax highlighting, and history suggestions so you look like a 10x developer.

## Key Features

- Zsh Bridge Engine: Absolute compatibility with your existing Zsh scripts, functions, and aliases. Zsh does the hard labor; Rust takes all the credit.
- Built-in Plugin Overlord (nyxsh-plugin): A dedicated internal tool to search, install, and yeet Zsh plugins without relying on massive, bloated third-party frameworks.
- Automated Sparse Checkout: A sneaky installer that snatches just a single plugin folder from giant monorepos (like the official OhMyZsh repo) without downloading a gigabyte of stuff you will never use. No GitHub login prompts, no headaches.
- Up/Down Arrow Time Travel: Press the Up arrow to cycle through your past typos, and press the Down arrow to return to your grim present reality.
- Ghost Text Psychic: Faintly displays your next move based on your history. Press the Right arrow to autocomplete and pretend you knew what you were doing all along.
- Live Judgment (Syntax Highlighting): Turns pastel green if the command actually exists, and flashes angry pastel red if you just smashed your keyboard randomly.
- Cozy Customization (.nyxshrc): Easily tweak your prompt colors, toggle Git branch info, or horde your favorite aliases in one place.

## System Requirements

Before forcing this shell onto your machine, make sure you have the usual suspects installed:
- Rust and Cargo (to bake the source code)
- Zsh (the engine that does the actual work)
- Git (so the plugin manager can clone things)
- Curl (so the plugin manager can roam the internet)

## How to Install

1. Clone this repository because copy-pasting is a developer's birthright:
```bash
   git clone [https://github.com/username/nyxsh.git](https://github.com/username/nyxsh.git)
   cd nyxsh
```
2. Let the Makefile do the manual labor:
```bash
sudo make install
```

## Managing Your Plugins

nyxsh comes with nyxsh-plugin, a built-in companion to manage your digital hoard of Zsh plugins:

* Stalking a Plugin:
    
Scours the OhMyZsh Wiki and global GitHub topics so you don't have to open a browser.
```bash
nyxsh-plugin --search zsh-autosuggestions
```

* Adopting a New Plugin:
Supports shorthand names (auto-detects the source) or the standard owner/repo format for independent Git repositories.
```bash
nyxsh-plugin --install zsh-z
nyxsh-plugin --install djui/alias-tips
```

* Banishing a Plugin:
Cleans up and kicks the plugin out of your config folder permanently.
```bash
nyxsh-plugin --remove zsh-z
```

Note: Please open a new terminal tab or restart nyxsh after installing/removing plugins, because computers are stubborn and need a fresh start.
Configuration

You can customize your prompt's identity by creating or editing ~/.nyxshrc in your home directory. It speaks basic ANSI 256 color codes.

* Here is an example setup for your .nyxshrc:
```bash
# Configure the nyxsh paintjob
user_color="153"
dir_color="147"
success_color="121"
error_color="203"
show_git="true"

# Horde your aliases here
alias ll="ls -la"
alias g="git status"
```
