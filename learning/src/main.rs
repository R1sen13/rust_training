mod points;
mod iterations;
mod arrays_vectors;
mod string_str;
mod option;
mod result;
mod traits;

use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
struct User {
    id: i32,
    email: String,
    active: bool,
}

fn main() -> Result<(), serde_json::Error> {
    let user = User {
        id: 1,
        email: String::from("test@gmail.com"),
        active: true,
    };

    let json = serde_json::to_string_pretty(&user)?;
    println!("{}", json);
    Ok(())
}
