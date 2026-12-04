use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use crate::utility::{Day, Point};

fn parse_input(path: &Path) -> HashSet<Point> {
    let file = File::open(&path).unwrap();
    let reader = BufReader::new(file);

    let mut trees = HashSet::new();
    for (y, line) in reader.lines().enumerate() {
        for (x, c) in line.unwrap().chars().enumerate() {
            if c == '#' {
                trees.insert(Point::new(x as i64, y as i64));
            }
        }
    }

    trees
}

fn has_square(trees: &HashSet<Point>, top_left: Point, delta: i64) -> bool {
    let top_right = top_left + Point::new(delta, 0);
    let bottom_left = top_left + Point::new(0, delta);
    let bottom_right = top_left + Point::new(delta, delta);

    trees.contains(&top_right) && trees.contains(&bottom_left) && trees.contains(&bottom_right)
}

fn has_maybe_rotated_square(trees: &HashSet<Point>, top_left: Point, top_right: Point) -> bool {
    let delta = top_right - top_left;
    let bottom_left = top_left + Point::new(-delta.y, delta.x);
    let bottom_right = top_right + Point::new(-delta.y, delta.x);

    trees.contains(&bottom_left) && trees.contains(&bottom_right)
}

pub struct Day3 {}

impl Day for Day3 {
    fn day(&self) -> i32 {
        3
    }

    fn part_1(&self, input_root: &Path) -> String {
        let trees = parse_input(&input_root.join("day_3.txt"));

        // Get the bounds of the forest
        let mut max = Point::ORIGIN;
        for tree in &trees {
            max.x = max.x.max(tree.x);
            max.y = max.y.max(tree.y);
        }

        // Iterate over every tree and try to find the other 3
        let mut squares = 0;
        for &top_left in &trees {
            let mut searched = top_left + 1;
            while searched <= max {
                let delta = searched.x - top_left.x;
                if has_square(&trees, top_left, delta) {
                    squares += 1;
                }

                searched += 1;
            }
        }

        format!("Number of trees forming a square: {squares}")
    }

    fn part_2(&self, input_root: &Path) -> String {
        let trees = parse_input(&input_root.join("day_3.txt"));

        // Iterate over each pair of trees and find the other 2
        let mut squares = 0;
        for &top_left in &trees {
            for &top_right in &trees {
                if top_right.x <= top_left.x || top_right.y < top_left.y {
                    continue;
                }

                if has_maybe_rotated_square(&trees, top_left, top_right) {
                    squares += 1;
                }
            }
        }

        format!("Number of trees forming a square: {squares}")
    }
}
