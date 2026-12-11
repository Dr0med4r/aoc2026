use std::{collections::HashSet, fmt::Display, fs::read_to_string};

use array2d::Array2D;

fn main() {
    let input = read_to_string("input5").unwrap();
    part1(&input);
    part2(&input);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TileType {
    Obstruction,
    Trace,
    BotRight,
    BotLeft,
    TopRight,
    TopLeft,
    Vertical,
    Horizontal,
}

enum Directions {
    Top = 1,
    Bottom = 2,
    Left = 4,
    Right = 8,
}

#[derive(Debug, Clone, Copy)]
struct Tile {
    tile_type: TileType,
    connections: u8,
}

impl TryFrom<u8> for Tile {
    type Error = ();

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        use TileType::*;
        let tile_type = match value {
            3 => Vertical,
            12 => Horizontal,
            5 => TopLeft,
            9 => TopRight,
            6 => BotLeft,
            10 => BotRight,
            _ => return Err(()),
        };
        Ok(Tile::new(tile_type, 0))
    }
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self.tile_type {
                TileType::Obstruction => "█",
                TileType::Trace => "·",
                TileType::BotRight => "┌",
                TileType::BotLeft => "┐",
                TileType::TopRight => "└",
                TileType::TopLeft => "┘",
                TileType::Vertical => "│",
                TileType::Horizontal => "─",
            }
        )
    }
}

impl Tile {
    fn new(tile_type: TileType, connections: u8) -> Self {
        Self {
            tile_type,
            connections,
        }
    }
}

fn generate_connections(input: &str) -> Array2D<Tile> {
    let mut incomplete = HashSet::new();
    let map: Vec<Vec<Tile>> = input
        .trim()
        .lines()
        .map(|e| {
            e.chars()
                .map(|tile| {
                    use Directions::*;
                    use TileType::*;
                    let tile_type = match tile {
                        '#' => Obstruction,
                        '.' => Trace,
                        '|' => Vertical,
                        '-' => Horizontal,
                        'F' => BotRight,
                        '7' => BotLeft,
                        'L' => TopRight,
                        'J' => TopLeft,
                        a => panic!("unknown char {a}"),
                    };
                    match tile_type {
                        Obstruction => Tile::new(Obstruction, 0),
                        Vertical => Tile::new(Vertical, Top as u8 | Bottom as u8),
                        BotRight => Tile::new(BotRight, Right as u8 | Bottom as u8),
                        BotLeft => Tile::new(BotLeft, Left as u8 | Bottom as u8),
                        TopRight => Tile::new(TopRight, Top as u8 | Right as u8),
                        TopLeft => Tile::new(TopLeft, Top as u8 | Left as u8),
                        Horizontal => Tile::new(Horizontal, Left as u8 | Right as u8),
                        Trace => Tile::new(Trace, 0),
                    }
                })
                .collect()
        })
        .collect();
    let mut map = Array2D::from_rows(&map).unwrap();
    let mut traces = vec![];
    for (pos, tile) in map.enumerate_row_major() {
        if tile.tile_type != TileType::Trace {
            continue;
        }
        let connections = get_tile_connections(&map, pos);
        traces.push((pos, Tile::new(TileType::Trace, connections)));
        incomplete.insert(pos);
    }
    for (pos, tile) in traces {
        map.set(pos.0, pos.1, tile).unwrap();
    }
    let mut changed = true;
    while changed {
        changed = false;
        let mut changes = vec![];
        let mut done = HashSet::new();
        for pos in &incomplete {
            let tile = map.get_mut(pos.0, pos.1).unwrap();
            let connections = tile.connections;
            if connections.count_ones() == 2 {
                changed = true;
                done.insert(*pos);
                let new_tile = connections.try_into().unwrap();
                if pos.0 > 0 {
                    changes.push((pos.0 - 1, pos.1));
                }
                if pos.0 < map.num_rows() - 1 {
                    changes.push((pos.0 + 1, pos.1));
                }
                if pos.1 > 0 {
                    changes.push((pos.0, pos.1 - 1));
                }
                if pos.1 < map.num_columns() - 1 {
                    changes.push((pos.0, pos.1 + 1));
                }
                map.set(pos.0, pos.1, new_tile).unwrap();
            }
        }
        incomplete.retain(|e| !done.contains(e));
        for pos in changes {
            if let Some(tile) = map.get(pos.0, pos.1)
                && tile.tile_type != TileType::Trace
            {
                continue;
            }
            let connections = get_tile_connections(&map, pos);
            if let Some(tile) = map.get_mut(pos.0, pos.1) {
                tile.connections = connections;
            }
        }
    }
    map
}

fn get_tile_connections(map: &Array2D<Tile>, pos: (usize, usize)) -> u8 {
    let mut connections = 0;
    let mut real_connections = 0;
    if pos.0 > 0
        && let Some(tile) = map.get(pos.0 - 1, pos.1)
    {
        if tile.tile_type == TileType::Trace {
            connections |= Directions::Top as u8;
        }
        if tile.tile_type == TileType::Vertical
            || tile.tile_type == TileType::BotRight
            || tile.tile_type == TileType::BotLeft
        {
            real_connections |= Directions::Top as u8;
        }
    }
    if let Some(tile) = map.get(pos.0 + 1, pos.1) {
        if tile.tile_type == TileType::Trace {
            connections |= Directions::Bottom as u8;
        }
        if tile.tile_type == TileType::Vertical
            || tile.tile_type == TileType::TopRight
            || tile.tile_type == TileType::TopLeft
        {
            real_connections |= Directions::Bottom as u8;
        }
    }

    if pos.1 > 0
        && let Some(tile) = map.get(pos.0, pos.1 - 1)
    {
        if tile.tile_type == TileType::Trace {
            connections |= Directions::Left as u8;
        }
        if tile.tile_type == TileType::Horizontal
            || tile.tile_type == TileType::BotRight
            || tile.tile_type == TileType::TopRight
        {
            real_connections |= Directions::Left as u8;
        }
    }
    if let Some(tile) = map.get(pos.0, pos.1 + 1) {
        if tile.tile_type == TileType::Trace {
            connections |= Directions::Right as u8;
        }
        if tile.tile_type == TileType::Horizontal
            || tile.tile_type == TileType::TopLeft
            || tile.tile_type == TileType::BotLeft
        {
            real_connections |= Directions::Right as u8;
        }
    }
    if real_connections.count_ones() == 2 {
        return real_connections;
    }
    connections | real_connections
}

fn part1(input: &str) {
    let map = generate_connections(input);
    print_map(&map);
    let cost = get_cost(&map);
    println!("{cost}");
}

fn get_cost(map: &Array2D<Tile>) -> i64 {
    let mut cost = 0;
    for (pos, tile) in map.enumerate_row_major() {
        use TileType::*;
        let base_cost = match tile.tile_type {
            Obstruction => 0,
            Trace => 0,
            BotRight => 5,
            BotLeft => 7,
            TopRight => 11,
            TopLeft => 13,
            Vertical => 2,
            Horizontal => 3,
        };
        let multiplier = 1 + pos.0 + pos.1 * 1000;
        cost += base_cost * multiplier as i64;
    }
    cost
}

fn print_map(map: &Array2D<Tile>) {
    for (pos, tile) in map.enumerate_row_major() {
        print!("{tile}");
        if pos.1 == map.num_columns() - 1 {
            println!();
        }
    }
}

fn part2(input: &str) {
    let mut map = generate_connections(input);
    fill_connections(&mut map);
    print_map(&map);
    let cost = get_cost(&map);
    println!("{cost}");
}

fn fill_connections(map: &mut Array2D<Tile>) {
    todo!()
}
