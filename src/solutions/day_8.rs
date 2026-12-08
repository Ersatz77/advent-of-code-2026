use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use crate::utility::Day;

fn parse_input(path: &Path) -> (Vec<char>, usize, usize) {
    let file = File::open(path).unwrap();
    let reader = BufReader::new(file);

    let mut lines = reader.lines();
    let raw_seed = lines.next().unwrap().unwrap();
    let raw_start = lines.next().unwrap().unwrap();
    let raw_length = lines.next().unwrap().unwrap();

    let (_, raw_seed_value) = raw_seed.split_once(": ").unwrap();
    let (_, raw_start_value) = raw_start.split_once(": ").unwrap();
    let (_, raw_length_value) = raw_length.split_once(": ").unwrap();

    let seed: Vec<char> = raw_seed_value.chars().collect();
    let start: usize = raw_start_value.trim().parse().unwrap();
    let length: usize = raw_length_value.trim().parse().unwrap();

    (seed, start, length)
}

fn nth_letter(seed: &[char], mut idx: usize) -> char {
    let seed_length = seed.len();
    while idx >= seed_length {
        idx -= seed_length;

        // Triangular numbers
        let root = ((8 * idx + 1).isqrt() - 1) / 2;
        let start = root * (root + 1) / 2;

        idx = 2 * root - (idx - start);
    }

    seed[idx]
}

pub struct Day8 {}

impl Day for Day8 {
    fn day(&self) -> i32 {
        8
    }

    fn part_1(&self, input_root: &Path) -> String {
        let (seed, start, length) = parse_input(&input_root.join("day_8.txt"));

        let password: String = (start..start + length)
            .map(|idx| nth_letter(&seed, idx - 1))
            .collect();

        format!("Password: {password}")
    }

    fn part_2(&self, input_root: &Path) -> String {
        let (seed, start, length) = parse_input(&input_root.join("day_8.txt"));

        const OFFSET: usize = 100_000_000_000_000;
        let password: String = (start + OFFSET..start + OFFSET + length)
            .map(|idx| nth_letter(&seed, idx - 1))
            .collect();

        format!("Password: {password}")
    }
}
