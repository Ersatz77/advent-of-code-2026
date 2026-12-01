use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use crate::utility::Day;

fn parse_input(path: &Path) -> Vec<i64> {
    let file = File::open(&path).unwrap();
    let reader = BufReader::new(file);

    let mut ids = Vec::new();
    for line in reader.lines() {
        let id: i64 = line.unwrap().trim().parse().unwrap();
        ids.push(id);
    }

    ids
}

pub struct Day1 {}

impl Day for Day1 {
    fn day_num(&self) -> i32 {
        1
    }

    fn part_1(&self, input_root: &Path) -> String {
        let ids = parse_input(&input_root.join("day_1.txt"));

        let mut counts: HashMap<i64, usize> = HashMap::new();
        for id in ids {
            *counts.entry(id).or_insert(0) += 1;
        }

        let mut sorted_counts: Vec<_> = counts.into_iter().collect();
        sorted_counts.sort_by(|lhs, rhs| rhs.1.cmp(&lhs.1));

        let result = sorted_counts
            .into_iter()
            .take(3)
            .fold(1, |acc, entry| acc * entry.0);

        format!("Product of the 3 most common IDs: {:?}", result)
    }

    fn part_2(&self, input_root: &Path) -> String {
        let ids = parse_input(&input_root.join("day_1.txt"));

        let mut counts: HashMap<i64, usize> = HashMap::new();
        for id in ids {
            *counts.entry(id).or_insert(0) += 1;
        }

        let mut sorted_counts: Vec<_> = counts.into_iter().collect();
        sorted_counts.sort_by(|lhs, rhs| lhs.1.cmp(&rhs.1));

        let result = sorted_counts
            .into_iter()
            .take(3)
            .fold(1, |acc, entry| acc * entry.0);

        format!("Product of the 3 least common IDs: {:?}", result)
    }
}
