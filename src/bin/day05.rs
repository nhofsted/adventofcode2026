use adventofcode2026::read_lines;
use std::collections::HashSet;
use regex::Regex;

fn main() {
    let re_press = Regex::new(r"\[(\d+)\]").expect("valid regex");
    let re_multiply = Regex::new(r"\[\*(\d+)\]").expect("valid regex");
    let re_divide = Regex::new(r"\[/(\d+)\]").expect("valid regex");
    let re_replace = Regex::new(r"\[(\d)->(\d)\]").expect("valid regex");
    let re_octal = Regex::new(r"\[oct\]").expect("valid regex");
    let re_backspace = Regex::new(r"\[bksp\]").expect("valid regex");

    if let Ok(lines) = read_lines("./data/day05/input.txt") {
        for buttons in lines.map_while(Result::ok) {
            
            let mut functions: Vec<Box<dyn Fn(i32) -> i32>> = Vec::new();

            for captures in re_press.captures_iter(&buttons) {
                if let Ok(num) = captures[1].parse::<i32>() {
                    functions.push(press(num));
                }
            }
            for captures in re_multiply.captures_iter(&buttons) {
                if let Ok(num) = captures[1].parse::<i32>() {
                    functions.push(multiply(num));
                }
            }
            for captures in re_divide.captures_iter(&buttons) {
                if let Ok(num) = captures[1].parse::<i32>() {
                    functions.push(divide(num));
                }
            }
            for captures in re_replace.captures_iter(&buttons) {
                let from = captures[1].to_string();
                let to = captures[2].to_string();
                functions.push(replace(from, to));
            }
            if re_octal.find(&buttons).is_some() {
                functions.push(octal());
            }
            if re_backspace.find(&buttons).is_some() {
                functions.push(backspace());
            }

            let mut reachable = HashSet::from([0]);
            for i in 1.. {
                let mut expansion = HashSet::new();
                for &number in &reachable {
                    for function in &functions {
                        let new_number = function(number);
                        if new_number < 10000 {
                            expansion.insert(new_number);
                        }
                    }
                }
                let len = reachable.len();
                reachable.extend(&expansion);
                if i == 3 {
                    let sum: i32 = reachable.iter().sum();
                    println!("sum of possible numbers after 3 presses: {sum}");
                }
                if len == reachable.len() {
                    break;
                }
            }
            let sum: i32 = reachable.iter().sum();
            println!("sum of possible numbers: {sum}");
        }
    }
}

fn press(number: i32) -> Box<dyn Fn(i32) -> i32> {
    Box::new(move |value| value * 10 + number)
}

fn multiply(number: i32) -> Box<dyn Fn(i32) -> i32> {
    Box::new(move |value| value * number)
}

fn divide(number: i32) -> Box<dyn Fn(i32) -> i32> {
    Box::new(move |value| value / number)
}

fn replace(from: String, to: String) -> Box<dyn Fn(i32) -> i32> {
    Box::new(move |value| value.to_string().replace(from.as_str(), to.as_str()).parse::<i32>().expect("expected valid number"))
}

fn octal() -> Box<dyn Fn(i32) -> i32> {
    Box::new(|value| format!("{value:o}").parse::<i32>().expect("expected valid number"))
}

fn backspace() -> Box<dyn Fn(i32) -> i32> {
    Box::new(|value| value / 10)
}