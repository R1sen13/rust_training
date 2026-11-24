mod points;
mod iterations;
mod arrays_vectors;
mod string_str;
mod option;
mod result;

use crate::points::{unique_points, Point};

fn main() {
    let points = [
        Point { x: 1, y: 2 },
        Point { x: 1, y: 2 },
        Point { x: 3, y: 4 },
    ];

    let unique = unique_points(&points);

    println!("{unique:?}");
    println!("{}", unique.len());
}
