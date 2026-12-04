use adventofcode2026::read_lines;

fn main() {
    let mut instructions: usize = 0;

    let mut concatenated_barcode = String::new();
    if let Ok(lines) = read_lines("./data/day04/input.txt") {
        for barcode in lines.map_while(Result::ok) {
            let shortest = count_instructions(&barcode);
            instructions += shortest;
            concatenated_barcode.push_str(&barcode);
        }
    }

    println!("instructions: {instructions}");
    let concatenated_instructions = count_instructions(&concatenated_barcode);
    println!("concatenated: {concatenated_instructions}");
}

fn count_instructions(barcode: &str) -> usize {
    let mut shortest: usize = 1;
    'search: loop {
        let mut code = vec!['?'; shortest];
        for (i, c) in barcode.chars().enumerate() {
            let pos: usize = i % shortest;
            if c != '?' && code[pos] != '?' && code[pos] != c {
                shortest += 1;
                continue 'search;
            } else if c != '?' {
                code[pos] = c;
            }
        }
        break;
    }
    shortest
}