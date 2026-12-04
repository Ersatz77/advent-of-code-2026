use std::path::Path;

use crate::utility::Day;

pub struct Day5 {}

impl Day for Day5 {
    fn day(&self) -> i32 {
        5
    }

    fn part_1(&self, input_root: &Path) -> String {
        format!("{:?}", input_root)
    }

    fn part_2(&self, input_root: &Path) -> String {
        format!("{:?}", input_root)
    }
    
}