use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
fn main() {
    let part = std::env::args().nth(1).unwrap_or_default();

    let file_path = PathBuf::from(format!("{}/input/02/input.txt", env!("CARGO_MANIFEST_DIR")));
    match fs::read_to_string(file_path) {
        Ok(file) => match part.as_str() {
            "1" => part1(&file),
            "2" => part2(&file),
            _ => println!("invalid argument"),
        },
        Err(_) => {
            println!("Error opening file");
        }
    }
}

fn part1(file: &str) {
    // println!("{:?}", file);
    let file = file.replace("\r\n", "");
    let mut current = 'r';
    let mut mappings: HashMap<char, i64> = HashMap::new();
    mappings.insert('r', 0);
    mappings.insert('o', 1);
    mappings.insert('y', 2);
    mappings.insert('g', 3);
    mappings.insert('b', 4);
    mappings.insert('v', 5);
    let mut total_distance: i64 = 0;
    for c in file.chars() {
        let start = *mappings.get(&current).unwrap();
        let mut destination = *mappings.get(&c).unwrap();

        if destination <= start {
            destination += 6;
        }
        let distance = destination - start;
        current = c;
        total_distance += distance;
    }
    println!("{:?}", total_distance);
}

fn part2(file: &str) {
    let file = file.replace("\r\n", "");
    let mut counts: HashMap<char, i64> = HashMap::new();
    let mut mappings: HashMap<char, i64> = HashMap::new();
    mappings.insert('r', 0);
    mappings.insert('o', 1);
    mappings.insert('y', 2);
    mappings.insert('g', 3);
    mappings.insert('b', 4);
    mappings.insert('v', 5);

    for c in file.chars() {
        counts.entry(c).and_modify(|item| *item += 1).or_insert(1);
    }

    println!("{:?}", counts);
    let mut total_distance = 0;

    let ordering = vec!['r', 'v', 'b', 'g', 'y', 'o'];
    for c in ordering {
        match counts.get(&c) {
            Some(number) => {
                total_distance += number * 6;
            }
            None => {
                println!("hello");
            }
        }
    }

    total_distance -= 5;

    println!("{:?}", total_distance);
}
