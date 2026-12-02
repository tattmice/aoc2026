use std::collections::{BinaryHeap, HashMap};
use std::fs;

const FILE_PATH: &'static str = "src/data/in.txt";

fn read_file(file_path: &str) -> String {
    return fs::read_to_string(file_path).expect("Unable to read the input file");
}

fn count3(input: &Vec<&str>, reverse: bool) -> i64 {
    let mut counts: HashMap<i64, i64> = HashMap::new();

    for s in input {
        let v: i64 = s.parse().unwrap();
        *counts.entry(v).or_default() += 1;
    }

    let mut heap = BinaryHeap::new();
    for (v, count) in counts {
        let key = if reverse { -count } else { count };
        heap.push((key, v));
    }

    let mut acc = 1;
    for _ in 0..3 {
        acc = acc * heap.pop().unwrap().1
    }

    return acc;
}

fn part1(input: &Vec<&str>) -> i64 {
    return count3(input, false);
}

fn part2(input: &Vec<&str>) -> i64 {
    return count3(input, true);
}

fn main() {
    let contents = read_file(FILE_PATH);
    let input: Vec<&str> = contents.split('\n').collect();

    let p1 = part1(&input);
    println!("Part 1: {}", p1);

    let p2 = part2(&input);
    println!("Part 2: {}", p2);
}
