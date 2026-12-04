use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use crate::utility::Day;

fn parse_input(path: &Path) -> Vec<String> {
    let file = File::open(path).unwrap();
    let reader = BufReader::new(file);

    reader.lines().map(|line| line.unwrap()).collect()
}

fn check_stride(barcode: &str, stride_length: usize) -> bool {
    for start_pos in 0..stride_length {
        let mut colors: HashSet<char> = barcode
            .chars()
            .skip(start_pos)
            .step_by(stride_length)
            .collect();
        colors.remove(&'?');

        if colors.len() > 1 {
            return false;
        }
    }

    true
}

fn num_instructions(barcode: &str) -> usize {
    for stride_length in 1..barcode.chars().count() {
        if check_stride(barcode, stride_length) {
            return stride_length;
        }
    }

    barcode.chars().count()
}

pub struct Day4 {}

impl Day for Day4 {
    fn day(&self) -> i32 {
        4
    }

    fn part_1(&self, input_root: &Path) -> String {
        let barcodes = parse_input(&input_root.join("day_4.txt"));

        let instructions = barcodes
            .into_iter()
            .fold(0, |acc, barcode| acc + num_instructions(&barcode));

        format!("Instructions needed to print the barcodes: {instructions}")
    }

    fn part_2(&self, input_root: &Path) -> String {
        let barcodes = parse_input(&input_root.join("day_4.txt"));
        let barcode: String = barcodes.into_iter().collect();

        let instructions = num_instructions(&barcode);

        format!("Instructions needed to print the full barcode: {instructions}")
    }
}
