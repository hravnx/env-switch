use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

fn main() {
    if let Err(error) = run() {
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let env_files = find_env_files(".")?;

    if env_files.is_empty() {
        println!("No files matching .env.template.* were found in the current directory.");
        return Ok(());
    }

    println!("Available environment files:");
    for (index, path) in env_files.iter().enumerate() {
        println!("{}. {}", index + 1, path.display());
    }

    let selected_index = prompt_for_selection(env_files.len())?;
    let selected_file = &env_files[selected_index];

    fs::copy(selected_file, ".env")?;

    println!("Copied {} to .env", selected_file.display());

    Ok(())
}

fn find_env_files(dir: impl AsRef<Path>) -> io::Result<Vec<PathBuf>> {
    let mut matches = Vec::new();

    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();

        if !entry.file_type()?.is_file() {
            continue;
        }

        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };

        if is_env_variant(name) {
            matches.push(PathBuf::from(name));
        }
    }

    matches.sort();
    Ok(matches)
}

fn is_env_variant(name: &str) -> bool {
    matches!(
        name.strip_prefix(".env.template."),
        Some(suffix) if !suffix.is_empty()
    )
}

fn prompt_for_selection(count: usize) -> Result<usize, Box<dyn std::error::Error>> {
    loop {
        print!("Select a file by number (1-{count}): ");
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;

        let trimmed = input.trim();
        let parsed = match trimmed.parse::<usize>() {
            Ok(value) => value,
            Err(_) => {
                println!("Please enter a valid number.");
                continue;
            }
        };

        if (1..=count).contains(&parsed) {
            return Ok(parsed - 1);
        }

        println!("Please choose a number between 1 and {count}.");
    }
}
