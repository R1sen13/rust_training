mod points;
mod iterations;
mod arrays_vectors;
mod string_str;
mod option;
mod result;
mod traits;

use std::io::Error;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;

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
    let path = PathBuf::from(".").join("shared").join("settings.json");
    let file = File::open(&path)?;
    let reader = BufReader::new(file);

    for line in reader.lines() {
        let line = line?;

        if line.contains("ERROR") {
            println!("{}", line);
        }
    }

    Ok(())
}
