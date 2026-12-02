use std::{fs::read_to_string, process::exit};

const R: i32 = 0;
const O: i32 = 1;
const Y: i32 = 2;
const G: i32 = 3;
const B: i32 = 4;
const V: i32 = 5;

fn next(current: i32, mut color: i32, value: &mut i32) -> i32 {
    if color <= current {
        color += 6;
    }
    *value += color - current;
    color % 6
}

fn calculate_len(input: &[i32]) -> i32 {
    let mut value = 0;
    let mut current = 0;
    for color in input {
        current = next(current, *color, &mut value);
    }
    value
}

fn main() {
    let input = read_to_string("input").unwrap();
    let colors: Vec<i32> = input
        .trim()
        .chars()
        .map(|e| match e {
            'r' => R,
            'o' => O,
            'y' => Y,
            'g' => G,
            'b' => B,
            'v' => V,
            a => panic!("saw '{a}'"),
        })
        .collect();
    part1(&colors);
    part2(&colors);
}

fn part1(colors: &[i32]) {
    let value = calculate_len(colors);
    println!("{value}")
}

fn part2(colors: &[i32]) {
    let mut colors: Vec<i32> = colors.to_vec();
    colors.sort_by_key(|a| (a + 5) % 6);
    colors.reverse();
    let value = calculate_len(&colors);
    println!("{value}")
}
