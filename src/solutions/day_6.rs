use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use crate::utility::{Day, Point};

type ConnectionMap = HashMap<i32, HashSet<i32>>;
type LightGrid = Vec<Vec<i32>>;

fn parse_input(path: &Path) -> HashMap<i32, HashSet<i32>> {
    let file = File::open(path).unwrap();
    let reader = BufReader::new(file);

    let mut connections = ConnectionMap::new();
    for line in reader.lines() {
        let line = line.unwrap();
        let parts: Vec<_> = line.split("-").collect();

        let id: i32 = parts.first().unwrap().trim().parse().unwrap();
        let adj: Vec<_> = parts
            .last()
            .unwrap()
            .split(",")
            .map(|adj| adj.trim().parse::<i32>().unwrap())
            .collect();

        for adj_id in adj {
            connections.entry(id).or_default().insert(adj_id);
            connections.entry(adj_id).or_default().insert(id);
        }
    }

    connections
}

fn build_light_grid(connections: &ConnectionMap) -> LightGrid {
    // Create a set of available light IDs
    let mut available_lights: HashSet<i32> = connections.keys().copied().collect();

    // Find all corners
    let mut corners: Vec<i32> = connections
        .iter()
        .filter(|(_, adj)| adj.len() == 2)
        .map(|(&id, _)| id)
        .collect();
    let starting_corner = corners.pop().unwrap();
    let other_corners: HashSet<i32> = corners.into_iter().collect();

    // Build the first row
    let mut first_row = Vec::<i32>::from([starting_corner]);
    available_lights.remove(&starting_corner);

    let mut current = starting_corner;
    while !other_corners.contains(&current) {
        if let Some(adj) = connections.get(&current) {
            for &adj_id in adj {
                // Skip adjacent IDs that were already used
                if !available_lights.contains(&adj_id) {
                    continue;
                }

                // Check how many connections an adjcent ID has and pick the first one with <=3
                if connections.get(&adj_id).is_some_and(|a| a.len() <= 3) {
                    first_row.push(adj_id);
                    available_lights.remove(&adj_id);
                    current = adj_id;
                    break;
                }
            }
        }
    }

    // Build the rest of the grid
    let mut light_grid: LightGrid = Vec::from([first_row]);
    while !available_lights.is_empty() {
        let mut current_row = Vec::<i32>::new();

        if let Some(previous_row) = light_grid.last() {
            for &id in previous_row {
                if let Some(adj) = connections.get(&id) {
                    for &adj_id in adj {
                        if !available_lights.contains(&adj_id) {
                            continue;
                        }

                        current_row.push(adj_id);
                        available_lights.remove(&adj_id);
                        break;
                    }
                }
            }
        }

        light_grid.push(current_row);
    }

    light_grid
}

pub struct Day6 {}

impl Day for Day6 {
    fn day(&self) -> i32 {
        6
    }

    fn part_1(&self, input_root: &Path) -> String {
        let connections = parse_input(&input_root.join("day_6.txt"));

        let light_grid = build_light_grid(&connections);
        let mid_x = light_grid[0].len() / 2;
        let mid_y = light_grid.len() / 2;

        let mid_id = light_grid[mid_y][mid_x];

        format!("ID of the light in the middle of the grid: {mid_id}")
    }

    fn part_2(&self, input_root: &Path) -> String {
        let connections = parse_input(&input_root.join("day_6.txt"));

        let light_grid = build_light_grid(&connections);

        let mut lights_to_find = HashMap::<i32, Point>::new();
        for (y, row) in light_grid.iter().enumerate() {
            for (x, &id) in row.iter().enumerate() {
                match id {
                    1 | 2 | 3 | 2026 => {
                        lights_to_find.insert(id, Point::new(x as i64, y as i64));
                    }
                    _ => {}
                }
            }
        }

        let mut light_1 = *lights_to_find.get(&1).unwrap();
        let mut light_2 = *lights_to_find.get(&2).unwrap();
        let mut light_3 = *lights_to_find.get(&3).unwrap();
        let mut light_2026 = *lights_to_find.get(&2026).unwrap();

        let should_swap = !(light_2.x < light_1.x && light_1.x < light_3.x
            || light_3.x < light_1.x && light_1.x < light_2.x);
        if should_swap {
            light_1 = Point::new(light_1.y, light_1.x);
            light_2 = Point::new(light_2.y, light_2.x);
            light_3 = Point::new(light_3.y, light_3.x);
            light_2026 = Point::new(light_2026.y, light_2026.x);
        }
        let sign_x = if light_2.x < light_1.x { 1 } else { -1 };
        let sign_y = if light_1.y < light_3.y { 1 } else { -1 };

        let x = 47 + sign_x * (light_2026.x - light_1.x);
        let y = 30 + sign_y * (light_2026.y - light_1.y);

        format!("Coordinates of the light with ID 2026: {x},{y}")
    }
}
