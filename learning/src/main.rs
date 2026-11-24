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

fn main() {
    let raw_name = "   Yegor   ";
    let name = cleanup_string(raw_name);

    let greeting = build_greeting(name);

    let mut log = String::new();
    append_message(&mut log, &greeting);
    append_message(&mut log, "Game started");

    println!("{log}");
}
