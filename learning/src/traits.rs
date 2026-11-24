pub struct Book {
    pub title: String,
    pub pages: u32,
}

pub struct Film {
    pub title: String,
    pub duration: u32,
}

pub trait Describable {
    fn describe(&self) -> String;
}

impl Describable for Book {
    fn describe(&self) -> String {
        let mut description = String::new();
        description.push_str(&self.title);
        description.push_str(": ");
        description.push_str(&self.pages.to_string());
        description
    }
}

impl Describable for Film {
    fn describe(&self) -> String {
        let mut description = String::new();
        description.push_str(&self.title);
        description.push_str(": ");
        description.push_str(&self.duration.to_string());
        description
    }
}

pub fn print_description(item: &impl Describable) {
    println!("{}", item.describe());
}

pub fn print_description_generic<T: Describable>(item: &T) {
    println!("{}", item.describe());
}