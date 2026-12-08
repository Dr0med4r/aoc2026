use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    fmt::Display,
    fs::read_to_string,
    ops::{Add, Sub},
};

#[derive(Debug, Clone, Copy)]
struct Point {
    x: i64,
    y: i64,
}

impl Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

impl Point {
    fn div(self, rhs: i64) -> Self {
        Point {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
    fn mul(self, rhs: i64) -> Self {
        Point {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}
impl Add for Point {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Sub for Point {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

struct Coordinates<'a> {
    coordinate_map: HashMap<&'a str, Vec<&'a str>>,
    filled_coordinate_map: RefCell<HashMap<&'a str, Point>>,
    reversed: RefCell<HashSet<&'a str>>,
}

impl<'a> Coordinates<'a> {
    fn new(coordinate_map: HashMap<&'a str, Vec<&'a str>>) -> Self {
        Self {
            coordinate_map,
            filled_coordinate_map: RefCell::new(HashMap::new()),
            reversed: RefCell::new(HashSet::new()),
        }
    }
    fn get_coordinates(&self, node: &'a str) -> Option<Point> {
        println!("requesting {node}");
        if self.filled_coordinate_map.borrow().contains_key(node) {
            println!("cache hit");
            return Some(*self.filled_coordinate_map.borrow().get(node).unwrap());
        }
        if !self.coordinate_map.contains_key(node) {
            let node_iter: Vec<(&&str, &Vec<&str>)> = self
                .coordinate_map
                .iter()
                .filter(|(_, instr)| instr.iter().any(|e| e.split(" ").any(|word| word == node)))
                .collect();
            println!("{node} contained in {node_iter:?}");
            let search_node = node;
            for (node, instructions) in node_iter {
                for instruction in instructions
                    .iter()
                    .filter(|e| e.split(" ").any(|word| word == search_node))
                {
                    if self.reversed.borrow().contains(instruction) {
                        continue;
                    }
                    self.reversed.borrow_mut().insert(instruction);

                    println!("{node}, {instruction}");
                    if let Some(point) =
                        self.get_from_instruction_reverse(search_node, node, instruction)
                    {
                        println!("found {search_node}: {point}");
                        self.reversed.borrow_mut().clear();
                        return Some(point);
                    }
                }
            }
            println!("wait what?");
            return None;
        }
        for instruction in self.coordinate_map.get(node).unwrap() {
            if let Some(point) = self.get_from_instruction(node, instruction) {
                return Some(point);
            }
        }

        panic!("point not found");
    }
    fn get_from_instruction_reverse(
        &self,
        search_node: &'a str,
        node: &'a str,
        instruction: &'a str,
    ) -> Option<Point> {
        println!("reverse: {search_node}, {node}, {instruction}");
        if instruction.starts_with("between") {
            let (node1, node2) = instruction
                .trim_prefix("between ")
                .split_once(" and ")
                .unwrap();
            if node1 == search_node {
                let point1 = self.get_coordinates(node2)?;
                let point2 = self.get_coordinates(node)?;
                let point = point1 + (point2 - point1).mul(2);
                self.filled_coordinate_map
                    .borrow_mut()
                    .insert(search_node, point);
                return Some(point);
            }
            if node2 == search_node {
                let point1 = self.get_coordinates(node1)?;
                let point2 = self.get_coordinates(node)?;
                let point = point1 + (point2 - point1).mul(2);
                self.filled_coordinate_map
                    .borrow_mut()
                    .insert(search_node, point);
                return Some(point);
            }
            return None;
        }
        if instruction.contains("from") {
            let (coordinates, _found_node) = instruction.split_once(" from ")?;
            let (x, y) = coordinates.split_once(",")?;
            let x = x.parse().unwrap();
            let y = y.parse().unwrap();
            let relative = Point { x, y };
            return Some(self.get_coordinates(node)? - relative);
        }
        println!("wait what");
        None
    }
    fn get_from_instruction(&self, node: &'a str, instruction: &'a str) -> Option<Point> {
        println!("get: {node}, {instruction}");
        if instruction.starts_with("at") {
            let (x, y) = instruction
                .split_once(" ")
                .unwrap()
                .1
                .split_once(",")
                .unwrap();
            let x = x.parse().unwrap();
            let y = y.parse().unwrap();
            let point = Point { x, y };
            self.filled_coordinate_map.borrow_mut().insert(node, point);
            return Some(point);
        }
        if instruction.starts_with("between") {
            let (node1, node2) = instruction
                .trim_prefix("between ")
                .split_once(" and ")
                .unwrap();
            let point1 = self.get_coordinates(node1)?;
            let point2 = self.get_coordinates(node2)?;
            return Some((point1 + point2).div(2));
        }
        if instruction.contains("from") {
            let (coordinates, node) = instruction.split_once(" from ")?;
            let (x, y) = coordinates.split_once(",")?;
            let x = x.parse().unwrap();
            let y = y.parse().unwrap();
            let relative = Point { x, y };
            return Some(self.get_coordinates(node)? + relative);
        }
        None
    }
}

fn get_coordinate_map(input: &str) -> HashMap<&str, Vec<&str>> {
    let mut map = HashMap::new();
    for line in input.trim().lines() {
        let (key, value) = line.split_once(" is ").unwrap();
        map.entry(key)
            .and_modify(|e: &mut Vec<&str>| e.push(value))
            .or_insert(vec![value]);
    }
    map
}
fn part1(input: &str) {
    let coordinate_map = get_coordinate_map(input);
    let coordinates = Coordinates::new(coordinate_map);
    let final_coordinates = coordinates.get_coordinates("SHOVEL").unwrap();
    println!("{final_coordinates}");
}

fn part2(input: &str) {
    let coordinate_map = get_coordinate_map(input);
    let coordinates = Coordinates::new(coordinate_map);
    let final_coordinates = coordinates.get_coordinates("X").unwrap();
    println!("{final_coordinates}");
}

fn main() {
    let input = read_to_string("input").unwrap();
    part1(&input);
    part2(&input);
}
