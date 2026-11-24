fn parse_number(input: &str) -> Result<i32, String> {
    let string = input.trim().parse::<i32>();
    if string.is_err() {
        Err(format!("Could not parse number: {}", input.trim()))
    } else {
        Ok(string.unwrap())
    }
}

fn calculate_sum(num1: &str, num2: &str) -> Result<i32, String> {
    let arg1 = parse_number(&num1)?;
    let arg2 = parse_number(&num2)?;
    Ok(arg1 + arg2)
}

fn find_number(arr: &[i32], target: i32) -> Option<i32> {
    for num in arr {
        if *num == target {
            return Some(*num);
        }
    }
    None
}

fn find_positive(arr: &[i32]) -> Option<i32> {
    for num in arr {
        if *num > 0 {
            return Some(*num);
        }
    }
    None
}

fn main() {
    println!("{:?}", find_number(&[1, 2, 3], 2));
    println!("{:?}", find_number(&[1, 2, 3], 8));

    println!("{:?}", find_positive(&[-5, -2, 4, 7]));
    println!("{:?}", find_positive(&[-5, -2]));
}
