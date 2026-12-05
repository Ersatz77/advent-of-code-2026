use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use crate::utility::Day;

enum Operation {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(char, char),
    Octal,
    Backspace,
}

impl Operation {
    fn parse(value: &str) -> Self {
        let parts = value.chars().collect::<Vec<char>>();
        match parts.as_slice() {
            ['[', 'b', 'k', 's', 'p', ']'] => Self::Backspace,
            ['[', 'o', 'c', 't', ']'] => Self::Octal,
            ['[', to, '-', '>', from, ']'] => Self::Replace(*to, *from),
            ['[', '*', v, ']'] => Self::Multiply(v.to_digit(10).unwrap() as u64),
            ['[', '/', v, ']'] => Self::Divide(v.to_digit(10).unwrap() as u64),
            ['[', v, ']'] => Self::Append(v.to_digit(10).unwrap() as u64),
            _ => unimplemented!(),
        }
    }

    fn apply(&self, time: u64) -> u64 {
        match self {
            Self::Append(v) => (time * 10) + v,
            Self::Multiply(v) => time * v,
            Self::Divide(v) => time / v,
            Self::Replace(from, to) => time
                .to_string()
                .chars()
                .map(|c| if c == *from { *to } else { c })
                .collect::<String>()
                .parse()
                .unwrap(),
            Self::Octal => format!("{:o}", time).parse().unwrap(),
            Self::Backspace => time / 10,
        }
    }
}

fn parse_input(path: &Path) -> Vec<Operation> {
    let file = File::open(path).unwrap();
    let reader = BufReader::new(file);

    let line = reader.lines().next().unwrap().unwrap();
    line.split_whitespace()
        .map(|v| Operation::parse(v))
        .collect()
}

pub struct Day5 {}

impl Day for Day5 {
    fn day(&self) -> i32 {
        5
    }

    fn part_1(&self, input_root: &Path) -> String {
        let operations = parse_input(&input_root.join("day_5.txt"));

        let mut seen = HashSet::<u64>::new();
        let mut to_visit = Vec::<u64>::from([0]);
        for _ in 0..3 {
            let mut next_to_visit = Vec::<u64>::new();
            for &value in &to_visit {
                for op in &operations {
                    let res = op.apply(value);
                    if seen.contains(&res) {
                        continue;
                    }

                    seen.insert(res);
                    next_to_visit.push(res);
                }
            }

            to_visit = next_to_visit;
        }

        let result: u64 = seen.iter().sum();

        format!("Sum of every reachable number after 3 button presses: {result}")
    }

    fn part_2(&self, input_root: &Path) -> String {
        let operations = parse_input(&input_root.join("day_5.txt"));

        let mut seen = HashSet::<u64>::new();
        let mut to_visit = Vec::<u64>::from([0]);
        while !to_visit.is_empty() {
            let mut next_to_visit = Vec::<u64>::new();
            for &value in &to_visit {
                for op in &operations {
                    let res = op.apply(value);
                    if seen.contains(&res) || res > 9999 {
                        continue;
                    }

                    seen.insert(res);
                    next_to_visit.push(res);
                }
            }

            to_visit = next_to_visit;
        }

        let result: u64 = seen.iter().sum();

        format!("Sum of every reachable number after any number of button presses: {result}")
    }
}
