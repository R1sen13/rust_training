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


fn cleanup_string(input: &str) -> &str {
   input.trim()
}

fn build_greeting(name: &str) -> String {
    let mut greeting = String::new();
    greeting.push_str("Hello, ");
    greeting.push_str(name);
    greeting.push('!');
    greeting
}

fn append_message(log: &mut String, message: &str) {
    log.push_str(message);
    log.push_str("\n");
}

fn sum_elements(arr: &[i32]) -> i32 {
    let mut sum = 0;
    for num in arr {
        sum += *num;
    }
    sum
}

fn double_elements(arr: &mut [i32]) {
    for num in arr {
        *num *= 2;
    }
}

fn sum_with_iterator(arr: &[i32]) -> i32 {
    arr.iter().copied().sum()
}

fn doubled(arr: &[i32]) -> Vec<i32> {
    arr.iter().copied().map(|x| x * 2).collect()
}

fn positive_numbers(arr: &[i32]) -> Vec<i32> {
    arr.iter().copied().filter(|x| *x > 0).collect()
}

fn contains_number(arr: &[i32], num: i32) -> bool {
    arr.iter().copied().any(|x| x == num)
}

fn main() {
    let arr = [10; 3];
    let arr_with_negatives = [10,-20,20,-42];

    println!("{:?}", doubled(&arr));
    println!("{}", sum_with_iterator(&arr));
    println!("{:?}", positive_numbers(&arr_with_negatives));
    println!("{}", contains_number(&arr, 11));
}
