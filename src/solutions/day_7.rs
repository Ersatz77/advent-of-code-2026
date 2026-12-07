use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use crate::utility::{Day, Point};

enum Instruction {
    At(Point),
    RelativeTo(String, Point),
    Between(String, String),
}

fn parse_input(path: &Path) -> HashMap<String, Instruction> {
    let file = File::open(path).unwrap();
    let reader = BufReader::new(file);

    let mut instructions = HashMap::<String, Instruction>::new();
    for line in reader.lines() {
        let line = line.unwrap();
        let parts: Vec<_> = line.split(" is ").collect();

        let location_name = parts.first().unwrap().to_string();
        let instruction_parts: Vec<_> = parts.last().unwrap().split(&[' ', ',']).collect();
        match instruction_parts.as_slice() {
            ["at", x, y] => {
                let x: i64 = x.trim().parse().unwrap();
                let y: i64 = y.trim().parse().unwrap();
                instructions.insert(location_name, Instruction::At(Point::new(x, y)));
            }
            ["between", loc_a, "and", loc_b] => {
                let loc_a = loc_a.to_string();
                let loc_b = loc_b.to_string();
                instructions.insert(location_name, Instruction::Between(loc_a, loc_b));
            }
            [offset_x, offset_y, "from", from_loc] => {
                let offset_x: i64 = offset_x.trim().parse().unwrap();
                let offset_y: i64 = offset_y.trim().parse().unwrap();
                let from_loc = from_loc.to_string();
                instructions.insert(
                    location_name,
                    Instruction::RelativeTo(from_loc, Point::new(offset_x, offset_y)),
                );
            }
            _ => {}
        }
    }

    instructions
}

fn resolve_locations(instructions: &HashMap<String, Instruction>) -> HashMap<String, Point> {
    let mut locations = HashMap::<String, Point>::new();

    let mut to_resolve: Vec<String> = instructions.keys().map(|k| k.to_owned()).collect();
    while !locations.contains_key("SHOVEL") {
        let mut next_to_resolve = Vec::<String>::new();

        for location_name in &to_resolve {
            let instruction = instructions.get(location_name).unwrap();
            let mut resolved = false;
            match instruction {
                Instruction::At(absolute_location) => {
                    locations.insert(location_name.to_owned(), *absolute_location);
                    resolved = true;
                }
                Instruction::Between(location_name_a, location_name_b) => {
                    if let Some(location_a) = locations.get(location_name_a) {
                        if let Some(location_b) = locations.get(location_name_b) {
                            let mid = (*location_a + *location_b) / 2;
                            locations.insert(location_name.to_owned(), mid);
                            resolved = true;
                        }
                    }
                }
                Instruction::RelativeTo(from_location_name, offset) => {
                    if let Some(from_location) = locations.get(from_location_name) {
                        let location = *from_location + *offset;
                        locations.insert(location_name.to_owned(), location);
                        resolved = true;
                    }
                }
            }

            if !resolved {
                next_to_resolve.push(location_name.to_owned());
            }
        }

        to_resolve = next_to_resolve;
    }

    locations
}

pub struct Day7 {}

impl Day for Day7 {
    fn day(&self) -> i32 {
        7
    }

    fn part_1(&self, input_root: &Path) -> String {
        let instructions = parse_input(&input_root.join("day_7.txt"));
        let locations = resolve_locations(&instructions);

        let shovel = locations.get("SHOVEL").unwrap();

        format!("Shovel is at: {},{}", shovel.x, shovel.y)
    }

    fn part_2(&self, _input_root: &Path) -> String {
        // Solved with Z3
        format!("X is at: 17387,11625")
    }
}
