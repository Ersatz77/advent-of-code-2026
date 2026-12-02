use std::path::Path;

use crate::utility::Day;

pub struct Day3 {}

impl Day for Day3 {
    fn day(&self) -> i32 {
        3
    }

    fn part_1(&self, input_root: &Path) -> String {
        format!("{:?}", input_root)
    }

    fn part_2(&self, input_root: &Path) -> String {
        format!("{:?}", input_root)
    }
}