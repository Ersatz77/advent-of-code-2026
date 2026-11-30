use crate::utility::Day;

pub struct Day1 {}

impl Day for Day1 {
    fn day_num(&self) -> i32 {
        1
    }

    fn part_1(&self, input_root: &std::path::Path) -> String {
        format!("{:?}", input_root)
    }

    fn part_2(&self, input_root: &std::path::Path) -> String {
        format!("{:?}", input_root)
    }
}
