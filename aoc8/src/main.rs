use std::f64;
use std::fs::read_to_string;

fn main() {
    let input = read_to_string("input").unwrap();
    part1(&input);
    part2(&input);
}

fn extend_seed(seed: &mut String, count: usize) {
    let start = seed[count - 1..2 * count - 1].to_string();
    seed.extend(start.chars().rev());
}

fn part1(input: &str) {
    let mut lines = input.trim().lines();
    let mut seed = lines.next().unwrap().trim_prefix("Seed: ").to_string();
    let pw_start: usize = lines
        .next()
        .unwrap()
        .trim_prefix("Password start: ")
        .parse()
        .unwrap();
    let pw_length: usize = lines
        .next()
        .unwrap()
        .trim_prefix("Password length: ")
        .parse()
        .unwrap();
    let mut count = 1;
    while seed.len() < pw_start + pw_length {
        println!("{seed}");
        extend_seed(&mut seed, count);
        count += 1;
    }
    println!("{}", &seed[pw_start - 1..pw_start + pw_length - 1]);
}

fn get_prev_index(index: f64, len: f64) -> f64 {
    let mut value = 1.0 / 2.0 * ((8.0 * index + 1.0).sqrt() - 1.0);
    value = value.ceil();

    let cycle_end = (value + 1.0) * value / 2.0;

    let offset = cycle_end - index;

    let pos = value + offset - len;
    println!("index: {index}");
    println!("{cycle_end}: {value} + {offset} - {len} = {pos}");
    pos
}

fn get_at_index(seed: &str, index: u64) -> char {
    let len = seed.len() as u64;
    let mut index = index - len;
    loop {
        let pos = get_prev_index(index as f64, len as f64);
        if pos <= 0.1 {
            println!("pos1: {pos}");
            index = (pos + len as f64) as u64 - 1;
            println!("index: {index}");
            break;
        }
        index = pos as u64;
    }

    seed.chars().nth(index as usize).unwrap()
}

fn part2(input: &str) {
    let mut lines = input.trim().lines();
    let seed = lines.next().unwrap().trim_prefix("Seed: ").to_string();
    let mut pw_start: u64 = lines
        .next()
        .unwrap()
        .trim_prefix("Password start: ")
        .parse()
        .unwrap();
    pw_start = pw_start.strict_add(100000000000000);

    let pw_length: u64 = lines
        .next()
        .unwrap()
        .trim_prefix("Password length: ")
        .parse()
        .unwrap();
    let mut pw = String::new();
    for index in pw_start..pw_start + pw_length {
        pw.push(get_at_index(&seed, index));
    }
    println!("{pw}");
}
