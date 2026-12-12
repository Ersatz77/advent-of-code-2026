use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::Read;
use std::path::Path;

use crate::utility::{Day, Point};

struct Region {
    empty: HashSet<Point>,
    robots: Vec<Point>,
    shelters: Vec<Point>,
}

fn parse_input(path: &Path) -> Vec<Region> {
    let mut file = File::open(path).unwrap();

    let mut all_lines = String::new();
    file.read_to_string(&mut all_lines).unwrap();

    let mut regions = Vec::<Region>::new();
    for region in all_lines.split("\n\n") {
        let mut empty = HashSet::<Point>::new();
        let mut robots = Vec::<Point>::new();
        let mut shelters = Vec::<Point>::new();
        for (y, line) in region.lines().enumerate() {
            for (x, c) in line.chars().enumerate() {
                let p = Point::new(x as i64, y as i64);

                if c != '#' {
                    empty.insert(p);
                }

                match c {
                    '@' => robots.push(p),
                    'S' => shelters.push(p),
                    _ => (),
                }
            }
        }

        regions.push(Region {
            empty,
            robots,
            shelters,
        });
    }

    regions
}

fn walk_region(region: &Region, from_robots: bool) -> HashMap<Point, u64> {
    let mut visited = HashMap::<Point, u64>::new();
    let mut to_visit = VecDeque::<(Point, u64)>::new();

    if from_robots {
        for &p in &region.robots {
            visited.insert(p, 0);
            to_visit.push_back((p, 0));
        }
    } else {
        for &p in &region.shelters {
            visited.insert(p, 0);
            to_visit.push_back((p, 0));
        }
    }

    while let Some((current, cost)) = to_visit.pop_front() {
        for next in current.adjacent_cardinal() {
            if region.empty.contains(&next) && !visited.contains_key(&next) {
                visited.insert(next, cost + 1);
                to_visit.push_back((next, cost + 1));
            }
        }
    }

    visited
}

fn find_max_cost(positions: &[Point], costs: &HashMap<Point, u64>) -> u64 {
    positions
        .iter()
        .map(|r| costs.get(r).copied().unwrap())
        .max()
        .unwrap()
}

fn broadcast_region(region: &Region) -> u64 {
    let costs = walk_region(&region, false);

    let mut seen = HashMap::<Vec<Point>, u64>::new();
    seen.insert(region.robots.to_vec(), 0);

    let mut heap = BinaryHeap::from([(
        Reverse((find_max_cost(&region.robots, &costs), 0u64)),
        region.robots.to_vec(),
    )]);
    while let Some((Reverse((max_cost, current_cost)), robots)) = heap.pop() {
        if max_cost == current_cost {
            return max_cost;
        }

        if *seen.get(&robots).unwrap() < current_cost {
            continue;
        }

        for adj in Point::ORIGIN.adjacent_cardinal() {
            let next: Vec<_> = robots
                .iter()
                .map(|&r| {
                    let p = r + adj;
                    if region.empty.contains(&p) { p } else { r }
                })
                .collect();

            if seen.get(&next).is_none_or(|&v| v > current_cost + 1) {
                seen.insert(next.clone(), current_cost + 1);
                let next_max = find_max_cost(&next, &costs);
                heap.push((
                    Reverse((current_cost + 1 + next_max, current_cost + 1)),
                    next,
                ));
            }
        }
    }

    0
}

pub struct Day10 {}

impl Day for Day10 {
    fn day(&self) -> i32 {
        10
    }

    fn part_1(&self, input_root: &Path) -> String {
        let regions = parse_input(&input_root.join("day_10.txt"));

        let mut total_cost: u64 = 1;
        for region in regions {
            let costs = walk_region(&region, true);
            let mut region_cost: u64 = 0;
            for shelter in &region.shelters {
                if let Some(cost) = costs.get(shelter) {
                    region_cost += cost;
                }
            }

            total_cost *= region_cost;
        }

        format!("Instructions required to move every robot into their shelter: {total_cost}")
    }

    fn part_2(&self, input_root: &Path) -> String {
        let regions = parse_input(&input_root.join("day_10.txt"));

        let mut total_cost: u64 = 1;
        for region in regions {
            total_cost *= broadcast_region(&region);
        }

        format!("Instructions required to move every robot into their shelter: {total_cost}")
    }
}
