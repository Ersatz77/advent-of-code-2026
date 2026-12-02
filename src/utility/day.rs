use std::path::Path;
use std::time::Instant;

pub struct DayResults {
    pub part_1_output: String,
    pub part_1_runtime: u128,
    pub part_2_output: String,
    pub part_2_runtime: u128,
}

pub trait Day {
    fn day(&self) -> i32;

    fn part_1(&self, input_root: &Path) -> String;
    fn part_2(&self, input_root: &Path) -> String;

    fn run(&self, input_root: &Path) -> DayResults {
        let start = Instant::now();
        let part_1_output = self.part_1(&input_root);
        let part_1_runtime = start.elapsed().as_millis();

        let start = Instant::now();
        let part_2_output = self.part_2(&input_root);
        let part_2_runtime = start.elapsed().as_millis();

        let part_1_output = format!("Day {} Part 1 | {}", self.day(), part_1_output);
        let part_2_output = format!("Day {} Part 2 | {}", self.day(), part_2_output);

        DayResults {
            part_1_output,
            part_1_runtime,
            part_2_output,
            part_2_runtime,
        }
    }
}
