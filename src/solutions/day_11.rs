use std::path::Path;

use crate::utility::Day;

pub struct Day11 {}

impl Day for Day11 {
    fn day(&self) -> i32 {
        11
    }

    fn part_1(&self, input_root: &Path) -> String {
        format!("{:?}", input_root)
    }

    fn part_2(&self, input_root: &Path) -> String {
        format!("{:?}", input_root)
    }
}
