mod points;
mod iterations;
mod arrays_vectors;
mod string_str;
mod option;
mod result;
mod traits;

use serde::{Serialize, Deserialize};

fn default_role() -> Role {
    Role::Client
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Role {
    Admin,
    Client,
    ServiceModerator,
}

#[derive(Debug, Serialize, Deserialize)]
struct User {
    id: u32,
    email: String,
    #[serde(default)]
    active: bool,
    #[serde(default = "default_role")]
    role: Role,
    #[serde(skip_deserializing)]
    password_hash: String,
}

fn main() -> Result<(), serde_json::Error> {
    let json = r#"
    {
        "id": 1,
        "email": "test@gmail.com",
        "password_hash": "aefwef"
    }
    "#;

    let user = serde_json::from_str::<User>(&json)?;

    println!("{:?}", user);
    println!("{}", user.password_hash);

    Ok(())
}
