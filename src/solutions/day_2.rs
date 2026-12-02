use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use crate::utility::Day;

pub struct Day2 {}

fn parse_input(path: &Path) -> String {
    let file = File::open(&path).unwrap();
    let reader = BufReader::new(file);
    reader.lines().next().unwrap().unwrap()
}

fn waypoint_index(c: char) -> i32 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!(),
    }
}

fn waypoint_sort_key(c: char) -> i32 {
    // Waypoint priority is basically in reverse
    match c {
        'r' => 0,
        'v' => 1,
        'b' => 2,
        'g' => 3,
        'y' => 4,
        'o' => 5,
        _ => unreachable!(),
    }
}

fn run_program(program: &str) -> i32 {
    let mut total_distance = 0;
    let mut current_idx = waypoint_index('r');

    for next_waypoint in program.chars() {
        let next_idx = waypoint_index(next_waypoint);
        let stepped = (next_idx - current_idx).rem_euclid(6);

        total_distance += if stepped == 0 { 6 } else { stepped };
        current_idx = next_idx;
    }

    total_distance
}

impl Day for Day2 {
    fn day(&self) -> i32 {
        2
    }

    fn part_1(&self, input_root: &Path) -> String {
        let program = parse_input(&input_root.join("day_2.txt"));

        let distance = run_program(&program);

        format!("Distance the robot travelled: {distance}")
    }

    fn part_2(&self, input_root: &Path) -> String {
        let program = parse_input(&input_root.join("day_2.txt"));

        // Sort waypoints so they cover more distance
        let mut program: Vec<char> = program.chars().collect();
        program.sort_by_key(|&c| waypoint_sort_key(c));
        let program: String = program.into_iter().collect();

        // Run program after sorting waypoints
        let distance = run_program(&program);

        format!("Distance the robot travelled: {distance}")
    }
}
