use std::{cmp::min, fs::read_to_string};

fn main() {
    let input = read_to_string("input").unwrap();
    let trees: Vec<Vec<bool>> = input
        .trim()
        .lines()
        .map(|e| {
            e.chars()
                .map(|e| match e {
                    '.' => false,
                    '#' => true,
                    a => panic!("unknown char {a}"),
                })
                .collect()
        })
        .collect();
    let grid = array2d::Array2D::from_rows(&trees).unwrap();
    let squares = count_squares(&grid);
    println!("{squares}");
    let squares = count_rotated_squares(&grid);
    println!("{squares}");
}

fn count_squares(grid: &array2d::Array2D<bool>) -> i32 {
    let mut count = 0;
    for row in 0..grid.num_rows() {
        for column in 0..grid.num_columns() {
            for size in 1..min(grid.num_rows() - row, grid.num_columns() - column) {
                if let Some(square) = is_square(grid, row, column, size, 0) {
                    if square {
                        count += 1;
                    }
                } else {
                    break;
                }
            }
        }
    }
    count
}

fn count_rotated_squares(grid: &array2d::Array2D<bool>) -> i32 {
    let mut count = 0;
    for row in 0..grid.num_rows() {
        for column in 0..grid.num_columns() {
            'size: for size in 1..min(grid.num_rows() - row, grid.num_columns() - column) {
                for rotation in 0..size {
                    if let Some(square) = is_square(grid, row, column, size, rotation) {
                        if square {
                            count += 1;
                        }
                    } else {
                        break 'size;
                    }
                }
            }
        }
    }
    count
}

fn is_square(
    grid: &array2d::Array2D<bool>,
    row: usize,
    column: usize,
    size: usize,
    rotation: usize,
) -> Option<bool> {
    let corners = [
        grid.get(row, column + rotation)?,
        grid.get(row + rotation, column + size)?,
        grid.get(row + size - rotation, column)?,
        grid.get(row + size, column + size - rotation)?,
    ];
    Some(corners.iter().all(|e| **e))
}
