use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
fn main() {
    let part = std::env::args().nth(1).unwrap_or_default();

    let file_path = PathBuf::from(format!("{}/input/01/input.txt", env!("CARGO_MANIFEST_DIR")));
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
    let mut counts: HashMap<&str, i64> = HashMap::new();
    let mut most_common_three: BinaryHeap<Reverse<(i64, &str)>> = BinaryHeap::new();

    for line in file.lines() {
        counts
            .entry(line)
            .and_modify(|item| *item += 1)
            .or_insert(1);
    }

    for (key, count) in counts {
        let tuple = (count, key);
        if most_common_three.len() < 3 {
            most_common_three.push(Reverse(tuple));
        } else {
            match most_common_three.peek() {
                Some(top) => {
                    if top.0.0 < tuple.0 {
                        most_common_three.pop();
                        most_common_three.push(Reverse(tuple));
                    }
                }
                None => {}
            }
        }
    }

    println!("{:?}", most_common_three);
}

fn part2(file: &str) {
    let mut counts: HashMap<&str, i64> = HashMap::new();
    let mut least_common_three: BinaryHeap<(i64, &str)> = BinaryHeap::new();

    for line in file.lines() {
        counts
            .entry(line)
            .and_modify(|item| *item += 1)
            .or_insert(1);
    }

    for (key, count) in counts {
        let tuple = (count, key);
        if least_common_three.len() < 3 {
            least_common_three.push(tuple);
        } else {
            match least_common_three.peek() {
                Some(top) => {
                    if top.0 > tuple.0 {
                        least_common_three.pop();
                        least_common_three.push(tuple);
                    }
                }
                None => {}
            }
        }
    }

    println!("{:?}", least_common_three);
}
