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
        ids.into_iter().for_each(|id| {
            counts
                .entry(id)
                .and_modify(|value| *value += 1)
                .or_insert(1);
        });

        let mut sorted_counts: Vec<_> = counts.into_iter().collect();
        sorted_counts.sort_by_key(|entry| entry.1);

        let result = sorted_counts
            .last_chunk::<3>()
            .map(|chunk| chunk.iter().fold(1, |acc, entry| acc * entry.0))
            .unwrap();

        format!("Product of the 3 most common IDs: {:?}", result)
    }

    fn part_2(&self, input_root: &Path) -> String {
        let ids = parse_input(&input_root.join("day_1.txt"));

        let mut counts: HashMap<i64, usize> = HashMap::new();
        ids.into_iter().for_each(|id| {
            counts
                .entry(id)
                .and_modify(|value| *value += 1)
                .or_insert(1);
        });

        let mut sorted_counts: Vec<_> = counts.into_iter().collect();
        sorted_counts.sort_by_key(|entry| entry.1);

        let result = sorted_counts
            .first_chunk::<3>()
            .map(|chunk| chunk.iter().fold(1, |acc, entry| acc * entry.0))
            .unwrap();

        format!("Product of the 3 least common IDs: {:?}", result)
    }
}
