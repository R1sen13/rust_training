use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub fn unique_points(arr: &[Point]) -> HashSet<Point> {
    let mut set = HashSet::new();
    for point in arr {
        set.insert(*point);
    }
    set
}