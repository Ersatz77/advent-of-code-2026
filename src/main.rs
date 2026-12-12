mod solutions;
mod utility;

use std::env;
use std::path::Path;

use crate::solutions::{Day1, Day2, Day3, Day4, Day5, Day6, Day7, Day8, Day9, Day10, Day11, Day12};

fn main() {
    let args: Vec<String> = env::args().collect();

    let input_root = args
        .get(1)
        .expect("Expected a path to a folder with inputs!");
    let input_root = Path::new(input_root);

    // Create solutions
    let mut solutions: Vec<Box<dyn utility::Day>> = Vec::with_capacity(12);
    solutions.push(Box::new(Day1 {}));
    solutions.push(Box::new(Day2 {}));
    solutions.push(Box::new(Day3 {}));
    solutions.push(Box::new(Day4 {}));
    solutions.push(Box::new(Day5 {}));
    solutions.push(Box::new(Day6 {}));
    solutions.push(Box::new(Day7 {}));
    solutions.push(Box::new(Day8 {}));
    solutions.push(Box::new(Day9 {}));
    solutions.push(Box::new(Day10 {}));
    solutions.push(Box::new(Day11 {}));
    solutions.push(Box::new(Day12 {}));

    // Run solutions
    print!("Advent of Code 2026\n{}\n", "-".repeat(80));

    let mut total_runtime = 0;
    for day in &solutions {
        let results = day.run(input_root);
        total_runtime += results.part_1_runtime + results.part_2_runtime;

        print!(
            "{} | Runtime: {}ms\n{} | Runtime: {}ms\n",
            results.part_1_output,
            results.part_1_runtime,
            results.part_2_output,
            results.part_2_runtime,
        );
    }

    print!("{}\nTotal runtime: {}ms\n", "-".repeat(80), total_runtime);
}
