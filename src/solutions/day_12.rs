use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use crate::utility::Day;

pub struct Day12 {}

impl Day for Day12 {
    fn day(&self) -> i32 {
        12
    }

    fn part_1(&self, input_root: &Path) -> String {
        format!("{:?}", input_root)
    }

    fn part_2(&self, input_root: &Path) -> String {
        format!("{:?}", input_root)
    }
}
