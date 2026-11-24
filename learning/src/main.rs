mod points;
mod iterations;
mod arrays_vectors;
mod string_str;
mod option;
mod result;
mod traits;

use traits::{Film, Book, print_description, print_description_generic};

fn main() {
    let book = Book {
        title: String::from("Book"),
        pages: 42,
    };

    let film = Film {
        title: String::from("Film"),
        duration: 130,
    };

    print_description(&film);
    print_description(&book);
    
    print_description_generic(&film);
    print_description_generic(&book);
}
