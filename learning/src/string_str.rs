pub fn cleanup_string(input: &str) -> &str {
    input.trim()
}

pub fn build_greeting(name: &str) -> String {
    let mut greeting = String::new();
    greeting.push_str("Hello, ");
    greeting.push_str(name);
    greeting.push('!');
    greeting
}

pub fn append_message(log: &mut String, message: &str) {
    log.push_str(message);
    log.push_str("\n");
}