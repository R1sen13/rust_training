mod points;
mod iterations;
mod arrays_vectors;
mod string_str;
mod option;
mod result;
mod traits;

use std::fs;
use std::io::Error;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::fs::OpenOptions;
use std::io::Write;


#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Theme {
    Dark,
    Light,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Language {
    Ru,
    En,
    It
}

#[derive(Debug, Serialize, Deserialize)]
struct Settings {
    notifications: bool,
    theme: Theme,
    language: Language,
}

fn main() -> Result<(), Error> {
    let directory = PathBuf::from(".").join("shared");

    let file_path = PathBuf::from(&directory).join("settings.json");

    let mut file = OpenOptions::new().create(true).append(true).open(&file_path)?;

    fs::create_dir_all(&directory)?;

    writeln!(file, "dwq")?;

    println!("{}", directory.display());

    println!("{}", file_path.display());
    println!("Is file: {}", file_path.is_file());
    println!("Is directory: {}", file_path.is_dir());
    println!("Exists: {}", file_path.exists());
    println!("{:?}", file_path.extension());
    println!("{:?}", file_path.file_name());
    println!("{:?}", file_path.parent());

    Ok(())
}
