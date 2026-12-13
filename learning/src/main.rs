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

    let file = PathBuf::from(&directory).join("settings.json");

    fs::create_dir_all(&directory)?;

    fs::write(&file, "{}")?;

    println!("{}", directory.display());

    println!("{}", file.display());
    println!("Is file: {}", file.is_file());
    println!("Is directory: {}", file.is_dir());
    println!("Exists: {}", file.exists());
    println!("{:?}", file.extension());
    println!("{:?}", file.file_name());
    println!("{:?}", file.parent());

    Ok(())
}
