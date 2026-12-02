use std::fs;

const FILE_PATH: &'static str = "src/data/in.txt";

fn read_file(file_path: &str) -> String {
    return fs::read_to_string(file_path)
        .expect("Unable to read the input file")
}

fn part1(input: &Vec<&str>) -> i64 {
    return 0;
}

fn part2(input: &Vec<&str>) -> i64 {
    return 0;
}

fn main() {
    let contents = read_file(FILE_PATH);
    let input: Vec<&str> = contents.split('\n').collect();

    let p1 = part1(&input);
    println!("Part 1: {}", p1);

    let p2 = part2(&input);
    println!("Part 2: {}", p2);
}
