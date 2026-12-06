use std::{collections::HashSet, fs::read_to_string};

#[derive(Debug)]
struct Operations {
    numbers: Vec<i64>,
    multiplications: Vec<i64>,
    divisions: Vec<i64>,
    replacements: Vec<(i64, i64)>,
    octal: bool,
    backspace: bool,
}

impl Operations {
    fn new(
        numbers: Vec<i64>,
        multiplications: Vec<i64>,
        divisions: Vec<i64>,
        replacements: Vec<(i64, i64)>,
        octal: bool,
        backspace: bool,
    ) -> Self {
        Self {
            numbers,
            multiplications,
            divisions,
            replacements,
            octal,
            backspace,
        }
    }
}

#[derive(Debug)]
enum Operation {
    Number,
    Multiplication,
    Division,
    Replacement,
}

fn parse_input(input: &str) -> Operations {
    let mut numbers = vec![];
    let mut multiplications = vec![];
    let mut divisions = vec![];
    let mut replacements = vec![];
    let mut octal = false;
    let mut backspace = false;
    let mut iterator = input.chars();
    let mut number = String::new();
    let mut operation = Operation::Number;
    let mut replacement_pair = (0, 0);
    while let Some(char) = iterator.next() {
        match char {
            '[' => {
                operation = Operation::Number;
            }
            'o' => {
                iterator.next();
                iterator.next();
                iterator.next();
                octal = true;
            }
            'b' => {
                iterator.next();
                iterator.next();
                iterator.next();
                iterator.next();
                backspace = true;
            }
            '*' => {
                operation = Operation::Multiplication;
            }
            '/' => {
                operation = Operation::Division;
            }
            '-' => {
                operation = Operation::Replacement;
                replacement_pair.0 = number.parse().unwrap();
                number.clear();
            }
            ']' => {
                match operation {
                    Operation::Number => numbers.push(number.parse().unwrap()),
                    Operation::Multiplication => multiplications.push(number.parse().unwrap()),
                    Operation::Division => divisions.push(number.parse().unwrap()),
                    Operation::Replacement => {
                        replacement_pair.1 = number.parse().unwrap();
                        replacements.push(replacement_pair);
                    }
                }
                number.clear();
            }
            a if a.is_ascii_digit() => {
                number.push(a);
            }
            _ => continue,
        }
    }
    Operations::new(
        numbers,
        multiplications,
        divisions,
        replacements,
        octal,
        backspace,
    )
}

fn sum_all_generated_numbers_max_len(operations: Operations) -> i64 {
    const MAX_LEN: usize = 3;
    let mut numbers = vec![HashSet::new(); MAX_LEN + 1];
    numbers[0].insert(0);
    for len in 1..=MAX_LEN {
        let (prev, current) = numbers.split_at_mut(len);
        for current_number in prev[prev.len() - 1].iter() {
            for number in &operations.numbers {
                current[0].insert(current_number * 10 + number);
            }
            for multiplication in &operations.multiplications {
                current[0].insert(current_number * multiplication);
            }
            for division in &operations.divisions {
                current[0].insert(current_number / division);
            }
            for replacement in &operations.replacements {
                let str = current_number.to_string();
                let str = str.replace(&replacement.0.to_string(), &replacement.1.to_string());
                current[0].insert(str.parse().unwrap());
            }
            if operations.octal {
                let str = format!("{:o}", current_number);
                current[0].insert(str.parse().unwrap());
            }
            if operations.backspace {
                current[0].insert(*current_number / 10);
            }
        }
    }
    HashSet::<&i64>::from_iter(numbers.iter().flatten())
        .into_iter()
        .sum()
}

fn insert_into_all(all: &mut HashSet<i64>, current: &mut HashSet<i64>, value: i64) -> bool {
    if value > 9999 {
        return false;
    }
    current.insert(value);
    all.insert(value)
}

fn sum_all_generated_numbers(operations: Operations) -> i64 {
    let mut numbers = vec![HashSet::new()];
    let mut all_numbers = HashSet::new();
    numbers[0].insert(0);
    let mut inserted = true;
    while inserted {
        let mut current = HashSet::new();
        let prev = &numbers[numbers.len() - 1];
        inserted = false;
        for current_number in prev.iter() {
            for number in &operations.numbers {
                let next_number = current_number * 10 + number;
                inserted = insert_into_all(&mut all_numbers, &mut current, next_number) || inserted;
            }
            for multiplication in &operations.multiplications {
                let next_number = current_number * multiplication;
                inserted = insert_into_all(&mut all_numbers, &mut current, next_number) || inserted;
            }
            for division in &operations.divisions {
                let next_number = current_number / division;
                inserted = insert_into_all(&mut all_numbers, &mut current, next_number) || inserted;
            }
            for replacement in &operations.replacements {
                let str = current_number.to_string();
                let str = str.replace(&replacement.0.to_string(), &replacement.1.to_string());
                let next_number = str.parse().unwrap();
                inserted = insert_into_all(&mut all_numbers, &mut current, next_number) || inserted;
            }
            if operations.octal {
                let str = format!("{:o}", current_number);
                let next_number = str.parse().unwrap();
                inserted = insert_into_all(&mut all_numbers, &mut current, next_number) || inserted;
            }
            if operations.backspace {
                let next_number = current_number / 10;
                inserted = insert_into_all(&mut all_numbers, &mut current, next_number) || inserted;
            }
        }
        numbers.push(current);
    }
    HashSet::<&i64>::from_iter(numbers.iter().flatten())
        .into_iter()
        .sum()
}

fn part1(input: &str) {
    let operations = parse_input(input);
    let sum = sum_all_generated_numbers_max_len(operations);
    println!("{sum}");
}

fn part2(input: &str) {
    let operations = parse_input(input);
    let sum = sum_all_generated_numbers(operations);
    println!("{sum}");
}

fn main() {
    let input = read_to_string("input").unwrap();
    part1(&input);
    part2(&input);
}
