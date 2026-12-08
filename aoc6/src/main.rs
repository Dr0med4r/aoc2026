use std::{
    collections::{HashMap, HashSet},
    fs::read_to_string,
    ops::{Add, Sub},
};

use array2d::Array2D;

fn parse_input(input: &str) -> HashMap<i64, Vec<i64>> {
    let input = input.trim();
    let mut grid: HashMap<i64, Vec<i64>> = HashMap::new();
    for line in input.lines() {
        if let Some((id, neighbors)) = line.split_once("-") {
            let neighbors: Vec<i64> = neighbors.split(",").map(|e| e.parse().unwrap()).collect();
            let id = id.parse().unwrap();
            for neighbor in &neighbors {
                grid.entry(*neighbor)
                    .and_modify(|e| e.push(id))
                    .or_insert(vec![id]);
            }
            grid.entry(id)
                .and_modify(|e| e.extend(neighbors.iter()))
                .or_insert(neighbors);
        }
    }
    grid
}

fn find_corner(grid: &HashMap<i64, Vec<i64>>) -> i64 {
    for (id, neighbors) in grid {
        if neighbors.len() == 2 {
            return *id;
        }
    }
    panic!("no corner found");
}

fn get_diagonal(
    grid: &HashMap<i64, Vec<i64>>,
    current: i64,
    prev: Option<(i64, i64)>,
) -> Option<(i64, i64, i64)> {
    let mut seen = HashMap::new();
    let mut new_neighbors = vec![];
    for neighbor in grid.get(&current).unwrap() {
        if let Some(prev) = prev
            && (*neighbor == prev.0 || *neighbor == prev.1)
        {
            continue;
        }
        new_neighbors.push(neighbor);
        for neighbor in grid.get(neighbor).unwrap() {
            seen.entry(neighbor)
                .and_modify(|e| {
                    *e += 1;
                })
                .or_insert(1);
        }
    }
    for (id, count) in seen {
        if count == 2 && new_neighbors.len() == 2 && *id != current {
            return Some((*id, *new_neighbors[0], *new_neighbors[1]));
        }
    }
    None
}

fn find_midpoint(grid: &HashMap<i64, Vec<i64>>) -> i64 {
    let mut current = find_corner(grid);
    let mut prev = None;
    let mut diagonal_list = vec![];
    diagonal_list.push(current);
    while let Some(diagonal) = get_diagonal(grid, current, prev) {
        // println!("{diagonal}");
        prev = Some((diagonal.1, diagonal.2));
        current = diagonal.0;
        diagonal_list.push(current);
    }
    diagonal_list[diagonal_list.len() / 2]
}

fn part1(input: &str) {
    let grid = parse_input(input);
    let middle = find_midpoint(&grid);
    println!("{middle}");
}

fn generate_array2d(neighbor_map: &HashMap<i64, Vec<i64>>) -> Array2D<i64> {
    let size = (neighbor_map
        .iter()
        .filter(|(_id, neighbors)| neighbors.len() < 4)
        .count()
        + 4)
        / 4;
    let mut grid: Array2D<i64> = Array2D::filled_with(0, size, size);
    let mut inserted = HashSet::new();
    let start_corner = find_corner(neighbor_map);
    inserted.insert(start_corner);
    grid.set(0, 0, start_corner).unwrap();
    let mut current_row = 0;
    let mut current_column = 1;
    loop {
        if current_column == size {
            current_column = 0;
            current_row += 1;
        }
        if current_row == size {
            break;
        }
        if current_row == 0 {
            let prev = *grid.get(current_row, current_column - 1).unwrap();
            for neighbor in neighbor_map.get(&prev).unwrap() {
                if neighbor_map.get(neighbor).unwrap().len() < 4 {
                    if !inserted.insert(*neighbor) {
                        continue;
                    }
                    grid.set(current_row, current_column, *neighbor).unwrap();
                }
            }
        } else if current_column == 0 {
            let mut neighbors = neighbor_map
                .get(grid.get(current_row - 1, current_column).unwrap())
                .unwrap()
                .clone();
            if current_row > 1
                && let Some(id) = grid.get(current_row - 2, current_column)
            {
                neighbors.retain(|e| e != id);
            }
            if let Some(id) = grid.get(current_row - 1, current_column + 1) {
                neighbors.retain(|e| e != id);
            }
            if neighbors.len() != 1 {
                panic!("too many elements in {neighbors:?}, {current_row}, {current_column}");
            }

            inserted.insert(neighbors[0]);
            grid.set(current_row, current_column, neighbors[0]).unwrap();
            current_column += 1;
            continue;
        } else {
            let above = neighbor_map
                .get(grid.get(current_row - 1, current_column).unwrap())
                .unwrap();
            let prev = neighbor_map
                .get(grid.get(current_row, current_column - 1).unwrap())
                .unwrap();
            for i in above {
                for j in prev {
                    if i == j && inserted.insert(*i) {
                        grid.set(current_row, current_column, *i).unwrap();
                    }
                }
            }
        }
        current_column += 1;
    }
    grid
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: i64,
    y: i64,
}

impl Add for Point {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Sub for Point {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl Point {
    fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    fn rotate_clockwise(self) -> Self {
        Point {
            x: self.y,
            y: -self.x,
        }
    }
    fn flip_x(self) -> Self {
        Point {
            x: -self.x,
            y: self.y,
        }
    }
}

fn part2(input: &str) {
    let grid = parse_input(input);
    let array = generate_array2d(&grid);
    let mut coordinates = vec![Point::new(47, 30), Point::new(29, 59), Point::new(56, 35)];
    // let coordinates = [Point::new(11, 20), Point::new(10, 22), Point::new(12, 20)];
    let expected = vec![1, 2, 3];
    let first_pos = array
        .enumerate_row_major()
        .find(|e| *e.1 == expected[0])
        .unwrap()
        .0;
    let first_pos = Point::new(
        (first_pos.0).try_into().unwrap(),
        (first_pos.1).try_into().unwrap(),
    );
    println!("first_pos: {first_pos:?}");
    let midpoint = Point::new(
        (array.num_columns() / 2).try_into().unwrap(),
        (array.num_rows() / 2).try_into().unwrap(),
    );
    println!("midpoint: {midpoint:?}");
    let mut rotations = 0;
    let mut flipped = false;
    let mut found = false;
    'flip: for flip in [false, true] {
        'rotation: for rotation in 0..=3 {
            println!("\nrotation: {rotation}, flip: {flip}");
            for (coordinate, expected) in coordinates.iter().zip(&expected) {
                // convert from global to local coordinate system
                let mut point_to_check = *coordinate - coordinates[0];
                if flip {
                    point_to_check = point_to_check.flip_x();
                }
                for _ in 0..rotation {
                    point_to_check = point_to_check.rotate_clockwise();
                }
                let point_in_array = point_to_check + first_pos;
                println!("point_to_check {point_to_check:?}, {expected}");
                println!("point_in_array {point_in_array:?}");
                if point_in_array.x < 0
                    || point_in_array.y < 0
                    || array
                        .get(
                            point_in_array.x.try_into().unwrap(),
                            point_in_array.y.try_into().unwrap(),
                        )
                        .is_none_or(|e| {
                            println!("in this point: {e}");
                            e != expected
                        })
                {
                    continue 'rotation;
                }
            }
            println!("found rotation and flip: {rotation}, {flip}");
            found = true;
            rotations = rotation;
            flipped = flip;
            break 'flip;
        }
    }
    if !found {
        panic!("did not find matching rotation and flip");
    }
    let search_id = 2026;
    // let search_id = 7;
    let found_pos = array
        .enumerate_row_major()
        .find(|e| *e.1 == search_id)
        .unwrap()
        .0;
    let mut found_point = Point::new(
        found_pos.0.try_into().unwrap(),
        found_pos.1.try_into().unwrap(),
    ) - midpoint;
    let mut rotated_first_pos = first_pos - midpoint;

    if flipped {
        found_point = found_point.flip_x();
        rotated_first_pos = rotated_first_pos.flip_x();
    }
    for _ in 0..rotations {
        found_point = found_point.rotate_clockwise();
        rotated_first_pos = rotated_first_pos.rotate_clockwise();
    }
    found_point = found_point + coordinates[0] - rotated_first_pos;
    println!("{rotations}, {flipped}, {found_point:?}");

    // println!("{array:?}");
}

fn main() {
    let input = read_to_string("input").unwrap();
    part1(&input);
    part2(&input);
}
