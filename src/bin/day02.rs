use adventofcode2026::{read_lines};

fn main() {
    const NUM_CHARS: usize = 6;
    let num_chars = i32::try_from(NUM_CHARS).unwrap();

    if let Ok(lines) = read_lines("./data/day02/input.txt") {
        for program in lines.map_while(Result::ok) {
            let mut histogram = [0i32; NUM_CHARS];
            
            let mut pos = 0i32;
            let mut distance = 0i32;
            for c in program.chars() {
                let index: usize = char_to_u8(c).into();
                let target: i32 = index.try_into().unwrap();
                histogram[index] += 1;
                let diff = target - pos;
                if diff > 0 {
                    distance += diff;
                } else {
                    distance += diff + num_chars;
                }
                pos = target;
            }
            print!("distance: {}\n", distance);

            let mut max_distance = 0i32;
            pos = 0i32;
            for i in (1..=6).rev() {
                let item = histogram[i % 6];
                if item > 0 {
                    let target = i32::try_from(i).unwrap();
                    let mut jump = target % 6 - pos;
                    if jump < 1 {
                        jump += num_chars;
                    }
                    max_distance += jump;
                    max_distance += (item - 1) * num_chars;
                    pos = target;
                }
            }
            print!("maximized distance: {}\n", max_distance);
        }
    }
}

fn char_to_u8(c: char) -> u8 {
    match c {
        'r'=> 0,
        'o'=> 1,
        'y'=> 2,
        'g'=> 3,
        'b'=> 4,
        'v'=> 5,
         _ => panic!("Unknown input")
    }
}