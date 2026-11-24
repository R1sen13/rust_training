pub fn sum_elements(arr: &[i32]) -> i32 {
    let mut sum = 0;
    for num in arr {
        sum += *num;
    }
    sum
}

pub fn double_elements(arr: &mut [i32]) {
    for num in arr {
        *num *= 2;
    }
}