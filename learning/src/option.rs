pub fn find_number(arr: &[i32], target: i32) -> Option<i32> {
    for num in arr {
        if *num == target {
            return Some(*num);
        }
    }
    None
}

pub fn find_positive(arr: &[i32]) -> Option<i32> {
    for num in arr {
        if *num > 0 {
            return Some(*num);
        }
    }
    None
}