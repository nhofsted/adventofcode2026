use adventofcode2026::{read_lines};
use std::collections::HashMap;

fn main() {
    let mut counts = HashMap::new();

    if let Ok(lines) = read_lines("./data/day01/sample.txt") {
        for line in lines.map_while(Result::ok) {
            if let Ok(gizmo) = line.parse::<i32>() {
                let count = counts.entry(gizmo).or_insert(0);
                *count += 1;
            }
        }
    }

    let mut entries: Vec<(&i32, &i32)> = counts.iter().collect();
    entries.sort_by(|&a, &b| b.1.cmp(a.1));
    println!("gizmos, contraptions, and apparatuses: {}", entries.iter().take(3).map(|e| e.0).product::<i32>());
    println!("thingamabobs, thingamajigs, and screws: {}", entries.iter().rev().take(3).map(|e| e.0).product::<i32>());
}