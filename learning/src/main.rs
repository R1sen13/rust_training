mod points;
mod iterations;
mod arrays_vectors;
mod string_str;
mod option;
mod result;
mod traits;

use std::fs;
use std::io::Error;

fn main() -> Result<(), Error> {
    fs::create_dir_all("./shared")?;

    fs::write("./shared/shared.json", "asd")?;

    let contents = fs::read_dir("./shared")?;

    println!("{:?}", contents);

    let content = fs::read_to_string("./shared/shared.json")?;

    println!("{}", content);

    fs::remove_file("./shared/shared.json")?;

    fs::remove_dir_all("./shared")?;

    Ok(())
}
