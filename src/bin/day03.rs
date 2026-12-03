use adventofcode2026::{read_lines};

fn main() {
    let mut map: Vec<Vec<bool>> = Vec::new();

    if let Ok(lines) = read_lines("./data/day03/input.txt") {
        for row in lines.map_while(Result::ok) {
            let mut tree_line: Vec<bool> = Vec::with_capacity(row.len());
            for char in row.chars() {
                tree_line.push(char == '#');
            }
            map.push(tree_line);
        }
    }

    let mut squares = 0i32;
    for row in 0..map.len()-1 {
        let tree_line = &map[row];
        for top_left in 0..tree_line.len()-1 {
            if tree_line[top_left] {
                for top_right in top_left+1..tree_line.len() {
                    if tree_line[top_right] {
                        let d = top_right-top_left;
                        if row + d < map.len() && map[row+d][top_left] && map[row+d][top_right] {
                            squares += 1;
                        }
                    }
                }
            }
        }
    }

    let mut rotated_squares = 0i32;
    for top_left_y in 0..map.len()-1 {
        let tree_line = &map[top_left_y];
        for top_left_x in 0..tree_line.len() - 1 {
            if tree_line[top_left_x] {
                for top_right_x in top_left_x + 1..tree_line.len() {
                    for top_right_y in top_left_y..map.len() {
                        if map[top_right_y][top_right_x] {
                            let dx = top_right_x - top_left_x;
                            let dy = top_right_y - top_left_y;
                            if top_left_y + dy + dx < map.len()
                                && top_left_x >= dy
                                && map[top_left_y + dy + dx][top_left_x + dx - dy]
                                && map[top_left_y + dx][top_left_x - dy]
                            {
                                rotated_squares += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    print!("squares: {}\n", squares);
    print!("rotated_squares: {}", rotated_squares);
}