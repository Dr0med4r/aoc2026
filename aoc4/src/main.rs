#![feature(string_remove_matches)]
use std::{fs::read_to_string, iter::zip};

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
    Unknown,
}

fn get_barcode(line: &str) -> Vec<Color> {
    line.chars()
        .map(|e| match e {
            'r' => Color::R,
            'o' => Color::O,
            'y' => Color::Y,
            'g' => Color::G,
            'b' => Color::B,
            'v' => Color::V,
            '?' => Color::Unknown,
            c => panic!("wrong type of char {c:?}"),
        })
        .collect()
}

fn get_instructions(barcode: Vec<Color>) -> usize {
    let mut start = 0;
    while let Some(c) = barcode.get(start) {
        if c != &Color::Unknown {
            break;
        }
        start += 1;
    }

    'cycle_len: for cycle_len in 1..=barcode.len() - start {
        // println!("checking len {cycle_len}");
        let mut cycle: Vec<Color> = barcode[start..start + cycle_len].to_vec();
        for index in (start + cycle_len..barcode.len()).step_by(cycle_len) {
            // println!(
            //     "checking index {index}:\n{:?}\n{:?}",
            //     cycle,
            //     &barcode[index..]
            // );
            for (cycle_element, element) in zip(cycle.iter_mut(), &barcode[index..]) {
                if *cycle_element == Color::Unknown && *element != Color::Unknown {
                    *cycle_element = *element;
                }
                if cycle_element != element && !(*element == Color::Unknown) {
                    // println!("violation found for len {cycle_len}");
                    continue 'cycle_len;
                }
            }
        }
        // println!("cycle: {cycle:?}");
        return cycle_len;
    }

    1
}

fn part1(input: &str) {
    let mut count = 0;
    for line in input.trim().lines() {
        let barcode = get_barcode(line);
        count += get_instructions(barcode);
    }
    println!("{count}");
}

fn part2(input: &str) {
    let mut input2 = input.to_string();
    input2.remove_matches("\n");
    let barcode = get_barcode(&input2);
    let count = get_instructions(barcode);
    println!("{count}");
}

fn main() {
    let input = read_to_string("input").unwrap();
    part1(&input);
    part2(&input);
}
