use std::{
    collections::{HashMap, HashSet},
    fs::read_to_string,
};

use array2d::Array2D;

fn main() {
    let input = read_to_string("input").unwrap();
    part1(&input);
    part2(&input);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Tile {
    Crystal,
    Path,
    Shelter,
    Robot,
}

fn generate_map(input: &str) -> Array2D<Tile> {
    let map: Vec<Vec<Tile>> = input
        .trim()
        .lines()
        .map(|e| {
            e.chars()
                .map(|tile| {
                    use Tile::*;
                    match tile {
                        '#' => Crystal,
                        '.' => Path,
                        '@' => Robot,
                        'S' => Shelter,
                        a => panic!("unknown char {a}"),
                    }
                })
                .collect()
        })
        .collect();
    Array2D::from_rows(&map).unwrap()
}

fn add_next_pos(
    map: &Array2D<Tile>,
    seen: &HashSet<(usize, usize)>,
    next_pos: &(usize, usize),
) -> bool {
    if let Some(next_tile) = map.get(next_pos.0, next_pos.1)
        && *next_tile != Tile::Crystal
        && !seen.contains(next_pos)
    {
        return true;
    }
    false
}

fn dijkstra(map: &Array2D<Tile>, start: (usize, usize)) -> Vec<(usize, usize)> {
    let mut current_pos = start;
    let mut current_tile = map.get(start.0, start.1).unwrap();
    let mut seen = HashSet::new();
    let mut open_tiles = vec![];
    let mut current_len = 0;
    let mut prev = HashMap::new();
    while *current_tile != Tile::Shelter {
        seen.insert(current_pos);
        if current_pos.0 > 0 {
            let next_pos = (current_pos.0 - 1, current_pos.1);
            if add_next_pos(map, &seen, &next_pos) {
                prev.insert(next_pos, current_pos);
                open_tiles.push((current_len + 1, next_pos))
            }
        }
        if current_pos.1 > 0 {
            let next_pos = (current_pos.0, current_pos.1 - 1);
            if add_next_pos(map, &seen, &next_pos) {
                prev.insert(next_pos, current_pos);
                open_tiles.push((current_len + 1, next_pos))
            }
        }
        if current_pos.0 < map.num_rows() - 1 {
            let next_pos = (current_pos.0 + 1, current_pos.1);
            if add_next_pos(map, &seen, &next_pos) {
                prev.insert(next_pos, current_pos);
                open_tiles.push((current_len + 1, next_pos))
            }
        }
        if current_pos.1 < map.num_columns() - 1 {
            let next_pos = (current_pos.0, current_pos.1 + 1);
            if add_next_pos(map, &seen, &next_pos) {
                prev.insert(next_pos, current_pos);
                open_tiles.push((current_len + 1, next_pos))
            }
        }
        open_tiles.sort_by_key(|a| std::cmp::Reverse(a.0));
        let next_pos = open_tiles.pop().unwrap();
        current_tile = map.get(next_pos.1.0, next_pos.1.1).unwrap();
        current_pos = next_pos.1;
        current_len += 1;
    }
    let mut path = vec![];
    path.push(current_pos);
    while let Some(previous) = prev.get(&current_pos) {
        path.push(*previous);
        current_pos = *previous;
    }
    path.reverse();

    path
}

fn part1(input: &str) {
    let mut sum: i64 = 1;
    for map in input.trim().split("\n\n") {
        let map = generate_map(map);
        let mut instructions = 0;
        for robot in map.enumerate_row_major().filter_map(|e| {
            if *e.1 == Tile::Robot {
                return Some(e.0);
            }
            None
        }) {
            let path = dijkstra(&map, robot);
            instructions += path.len() - 1;
        }
        sum *= instructions as i64;
        println!("{instructions}");
    }
    println!("{sum}")
}

fn part2(input: &str) {
    todo!()
}
