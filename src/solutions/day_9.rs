use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use crate::utility::{Day, Point};

type CircuitBoard = HashMap<Point, Vec<Point>>;

const UP: Point = Point::new(0, -1);
const DOWN: Point = Point::new(0, 1);
const LEFT: Point = Point::new(-1, 0);
const RIGHT: Point = Point::new(1, 0);
const ALL_DIRECTIONS: [Point; 4] = [UP, DOWN, LEFT, RIGHT];

fn shape_direction(shape: char) -> Option<[Point; 2]> {
    Some(match shape {
        '|' => [UP, DOWN],
        '-' => [LEFT, RIGHT],
        'F' => [DOWN, RIGHT],
        '7' => [DOWN, LEFT],
        'L' => [UP, RIGHT],
        'J' => [UP, LEFT],
        _ => return None,
    })
}

fn get_shape(point: Point, adj: &[Point]) -> Option<char> {
    if adj.len() != 2 {
        return None;
    }

    "|-F7LJ".chars().find(|&c| {
        let [dir_1, dir_2] = shape_direction(c).unwrap();
        adj.contains(&(point + dir_1)) && adj.contains(&(point + dir_2))
    })
}

fn parse_input(path: &Path) -> CircuitBoard {
    let file = File::open(path).unwrap();
    let reader = BufReader::new(file);

    let mut board = HashMap::new();
    for (y, line) in reader.lines().enumerate() {
        for (x, c) in line.unwrap().chars().enumerate() {
            let shape_pos = Point::new(x as i64, y as i64);
            let adj: Vec<Point>;
            if c == '.' {
                adj = shape_pos.adjacent_cardinal().into_iter().collect();
            } else if let Some(a) = shape_direction(c) {
                adj = a.into_iter().map(|d| shape_pos + d).collect();
            } else {
                continue;
            }

            board.insert(shape_pos, adj);
        }
    }

    board
}

fn links_back(board: &CircuitBoard, start: Point, end: Point) -> bool {
    board.get(&end).is_some_and(|adj| adj.contains(&start))
}

fn is_decided(board: &CircuitBoard, pos: Point) -> bool {
    board.get(&pos).unwrap().len() == 2
}

fn build_loop_from(board: &CircuitBoard, start: Point, next: Point) -> Option<(Point, usize)> {
    let (mut previous, mut current, mut chain_length) = (start, next, 2);
    while current != start && is_decided(board, current) {
        let next = board
            .get(&current)
            .unwrap()
            .iter()
            .find(|&p| *p != previous)?;
        (previous, current, chain_length) = (current, *next, chain_length + 1);
    }
    Some((current, chain_length))
}

fn check_adjacent(board: &CircuitBoard, shape_pos: Point, fix_loop: bool) -> Option<Vec<Point>> {
    let mut valid_adjacents: Vec<Point> = board
        .get(&shape_pos)
        .unwrap()
        .iter()
        .copied()
        .filter(|adj| links_back(board, shape_pos, *adj))
        .collect();
    let decided_adjacents: Vec<Point> = valid_adjacents
        .iter()
        .copied()
        .filter(|adj| is_decided(board, *adj))
        .collect();

    if decided_adjacents.len() == 2 {
        return Some(decided_adjacents);
    }

    if fix_loop && decided_adjacents.len() == 1 {
        let decided_adjacents = decided_adjacents[0];
        let (loop_end, loop_length) = build_loop_from(board, shape_pos, decided_adjacents)?;
        if loop_length < board.len() {
            valid_adjacents.retain(|adj| *adj != loop_end);
        }
    }

    Some(valid_adjacents)
}

fn fix_board(board: &mut CircuitBoard, fix_loop: bool) {
    let mut shape_positions: Vec<Point> = board.keys().copied().collect();
    let mut has_changed = true;
    while has_changed {
        has_changed = false;
        shape_positions.retain(|p| board.get(p).unwrap().len() > 2);
        for &shape_pos in &shape_positions {
            if let Some(valid_adjacents) = check_adjacent(board, shape_pos, fix_loop)
                && valid_adjacents != *board.get(&shape_pos).unwrap()
            {
                board.insert(shape_pos, valid_adjacents);
                has_changed = true;
            }
        }
    }
}

fn print_time(board: &CircuitBoard) -> i64 {
    let mut res = 0;
    for (shape_pos, adj) in board {
        if let Some(shape) = get_shape(*shape_pos, adj) {
            let mut cost = shape_pos.y + 1 + shape_pos.x * 1000;
            cost *= match shape {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => unreachable!(),
            };

            res += cost;
        }
    }

    res
}

pub struct Day9 {}

impl Day for Day9 {
    fn day(&self) -> i32 {
        9
    }

    fn part_1(&self, input_root: &Path) -> String {
        let mut board = parse_input(&input_root.join("day_9.txt"));

        fix_board(&mut board, false);
        let print_time = print_time(&board);

        format!("Microseconds needed to print the circuit board: {print_time}")
    }

    fn part_2(&self, input_root: &Path) -> String {
        let mut board = parse_input(&input_root.join("day_9.txt"));

        fix_board(&mut board, true);
        let print_time = print_time(&board);

        format!("Microseconds needed to print the circuit board: {print_time}")
    }
}
