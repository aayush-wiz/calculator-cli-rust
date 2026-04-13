use std::io::{Write, stdin, stdout};

fn main() {
    println!("Use the format (calculate num op num) to get the result");
    let mut input = String::new();
    loop {
        input.clear();

        print!(">>> ");
        stdout().flush().unwrap();

        // Read the input
        stdin()
            .read_line(&mut input)
            .expect("Failed to read line!!");

        let parts: Vec<&str> = input.split_whitespace().collect();

        // Exit condition
        if (parts.len() == 1) && (parts.contains(&"exit") || parts.contains(&"quit")) {
            println!("Goodbye !!");
            break;
        }

        // match patterns
        match parts.as_slice() {
            ["calculate", a, op, b] => {
                let n1: f64 = a.parse().unwrap_or(0.0);
                let n2: f64 = b.parse().unwrap_or(0.0);

                let result = match *op {
                    "+" => Some(n1 + n2),
                    "-" => Some(n1 - n2),
                    "*" => Some(n1 * n2),
                    "/" => Some(n1 / n2),
                    "%" => Some(n1 % n2),
                    _ => None,
                };

                match result {
                    Some(val) => println!("Result: {}", val),
                    None => println!("Invalid operator!!"),
                }
            }
            [] => continue,
            _ => println!(
                "Format: calculate [number] [operator] [number] (or type exit) (or type quit)"
            ),
        }
    }
}
