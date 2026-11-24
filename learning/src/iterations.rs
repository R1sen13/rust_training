pub fn sum_with_iterator(arr: &[i32]) -> i32 {
    arr.iter().copied().sum()
}

pub fn doubled(arr: &[i32]) -> Vec<i32> {
    arr.iter().copied().map(|x| x * 2).collect()
}

pub fn positive_numbers(arr: &[i32]) -> Vec<i32> {
    arr.iter().copied().filter(|x| *x > 0).collect()
}

pub fn contains_number(arr: &[i32], num: i32) -> bool {
    arr.iter().copied().any(|x| x == num)
}