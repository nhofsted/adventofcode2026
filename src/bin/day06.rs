use adventofcode2026::read_lines;
use std::collections::{HashMap, HashSet};

fn main() {

    let mut links: HashMap<i32, HashSet<i32>> = HashMap::new();

    if let Ok(lines) = read_lines("./data/day06/input.txt") {
        for description in lines.map_while(Result::ok) {
            let Some(node_map) = description.split_once("-") else { continue; };
            let Ok(n1) = node_map.0.parse::<i32>() else { continue; };
            for n2 in node_map.1.split(",").filter_map(|n| n.parse::<i32>().ok()) {
                let targets = links.entry(n1).or_default();
                targets.insert(n2);
                let targets = links.entry(n2).or_default();
                targets.insert(n1);
            }
        }
    }

    print_center(links.clone());
    find_2026(links);
}

fn print_center(mut links: HashMap<i32, HashSet<i32>>) {
    while links.len() > 1 {
        let mut edge: HashSet<i32> = HashSet::new();
        for entry in &links {
            if entry.1.len() < 4 {
                edge.insert(*entry.0);
            }
        }
        for n in &edge {
            links.remove(n);
        }
        for entry in links.values_mut() {
            entry.retain(|x| !edge.contains(x));
        }
    }

    if let Some(center) = links.iter().next() {
        println!("center: {}", center.0);
    }
}

fn find_2026(links: HashMap<i32, HashSet<i32>>) {
    let size = (links.len() as f64).sqrt() as usize;
    let mut grid: Vec<Vec<i32>> = vec![vec![0; size]; size];

    let mut todo = links.clone();
    for y in 0..size {
        for x in 0..size {
            if x == 0 && y == 0 {
                let Ok(corner) = find_corner(&links) else { panic!("No corner found") };
                grid[0][0] = corner;
                remove(&mut todo, &corner);
            } else if y == 0 {
                let left = grid[0][x-1];
                place_next(&links, &mut grid, &mut todo,  0, x, left);
            } else {
                let above = grid[y-1][x];
                place_next(&links, &mut grid, &mut todo, y, x, above);
            }
        }
    }

    let mut p1 = find_id(&grid, 1);
    let mut p2 = find_id(&grid, 2);
    let mut p3 = find_id(&grid, 3);
    let mut p2026 = find_id(&grid, 2026);
    let w = grid.len() as i32;

    for _ in 0..2 {
        for _ in 0..4 {
            let d = (47 - p1.0, 30 - p1.1);
            if (p2.0 + d.0, p2.1 + d.1) == (29, 59) && 
                (p3.0 + d.0, p3.1 + d.1) == (56, 35) {
                println!("2026 coords: {},{}", p2026.0 + d.0, p2026.1 + d.1);
            }
            p1 = rotate(p1, w);
            p2 = rotate(p2, w);
            p3 = rotate(p3, w);
            p2026 = rotate(p2026, w);
        }
        p1 = flip(p1);
        p2 = flip(p2);
        p3 = flip(p3);
        p2026 = flip(p2026);
    }
}

fn find_corner(links: &HashMap<i32, HashSet<i32>>) -> Result<i32, String> {
    for entry in links {
        if entry.1.len() == 2 {return Ok(*entry.0)}
    }
    Err("No corner found".to_string())
}

fn remove(links: &mut HashMap<i32, HashSet<i32>>, node: &i32) {
    let Some(neighbours) = links.get(node).cloned() else { return };
    links.remove(node);
    for neighbour in &neighbours {
        let Some(neighbour_links) = links.get_mut(neighbour) else { continue };
        neighbour_links.remove(node);
    }
}

fn place_next(links: &HashMap<i32, HashSet<i32>>, grid: &mut Vec<Vec<i32>>, todo: &mut HashMap<i32, HashSet<i32>>, y: usize, x: usize, anchor: i32) {
    let mut least_links = 5;
    let Some(candidates) = links.get(&anchor) else { panic!("Nothing above found") };
    for candidate in candidates {
        if todo.contains_key(candidate) {
            let Some(candidate_links) = links.get(candidate) else { panic!("anchor not found") };
            if candidate_links.contains(&anchor) {
                if candidate_links.len() < least_links {
                    least_links = candidate_links.len();
                    grid[y][x] = *candidate;
                }
            }
        }
    }
    remove(todo, &grid[y][x]);
}

fn find_id(grid: &Vec<Vec<i32>>, n: i32) -> (i32, i32)  {
    let size = grid.len();
    for y in 0..size {
        for x in 0..size {
            if grid[y][x] == n {
                return (x as i32, y as i32);
            }
        }
    }
    panic!("Couldn't find the node")
}

fn rotate(p: (i32, i32), s: i32) -> (i32, i32) {
    (s - p.1, p.0)
}

fn flip(p: (i32, i32)) -> (i32, i32) {
    (p.1, p.0)
}