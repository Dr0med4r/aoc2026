use std::{collections::HashMap, fs::read_to_string};

fn part_one(input: &str) {
    let mut map = HashMap::new();
    for line in input.lines() {
        map.entry(line)
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    }

    let mut result = 1;

    let mut entries = map.iter().collect::<Vec<(&&str, &i32)>>();

    entries.sort_by(|a, b| b.1.cmp(a.1));

    for i in 0..3 {
        result *= entries.get(i).unwrap().0.parse::<i32>().unwrap();
    }
    println!("{result}");
}

fn part_two(input: &str) {
    let mut map = HashMap::new();
    for line in input.lines() {
        map.entry(line)
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    }

    let mut result = 1;

    let mut entries = map.iter().collect::<Vec<(&&str, &i32)>>();

    entries.sort_by(|a, b| b.1.cmp(a.1));
    entries.reverse();

    for i in 0..3 {
        result *= entries.get(i).unwrap().0.parse::<i32>().unwrap();
    }
    println!("{result}");
}

fn main() {
    let input = read_to_string("input").unwrap();
    part_one(&input);
    part_two(&input);
}
