use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use crate::utility::Day;

enum Condition {
    LessThan,
    GreaterThan,
}

enum Instruction {
    Add(i64),
    SubtractFrom(i64),
    AddIf {
        value: i64,
        comparison: Condition,
        compare_to: i64,
    },
    SubtractFromIf {
        value: i64,
        comparison: Condition,
        compare_to: i64,
    },
}

impl Instruction {
    fn run(&self, acc: i64) -> i64 {
        match self {
            Self::Add(v) => acc + v,
            Self::SubtractFrom(v) => v - acc,
            Self::AddIf {
                value,
                comparison,
                compare_to,
            } => match comparison {
                Condition::GreaterThan => {
                    if acc > *compare_to {
                        acc + value
                    } else {
                        acc
                    }
                }
                Condition::LessThan => {
                    if acc < *compare_to {
                        acc + value
                    } else {
                        acc
                    }
                }
            },
            Self::SubtractFromIf {
                value,
                comparison,
                compare_to,
            } => match comparison {
                Condition::GreaterThan => {
                    if acc > *compare_to {
                        value - acc
                    } else {
                        acc
                    }
                }
                Condition::LessThan => {
                    if acc < *compare_to {
                        value - acc
                    } else {
                        acc
                    }
                }
            },
        }
    }
}

fn parse_input(path: &Path) -> Vec<Instruction> {
    let file = File::open(path).unwrap();
    let reader = BufReader::new(file);

    let mut program = Vec::<Instruction>::new();
    for line in reader.lines() {
        let line = line.unwrap();
        let (_, line) = line.split_once(" = ").unwrap();
        let parts: Vec<_> = line.split(" ").collect();

        match parts.as_slice() {
            &["acc", "+", value] => {
                let value: i64 = value.trim().parse().unwrap();
                program.push(Instruction::Add(value));
            }
            &[value, "-", "acc"] => {
                let value: i64 = value.trim().parse().unwrap();
                program.push(Instruction::SubtractFrom(value));
            }
            &["acc", "+", value, "if", "acc", ">", compare_to] => {
                let value: i64 = value.trim().parse().unwrap();
                let compare_to: i64 = compare_to.trim().parse().unwrap();
                program.push(Instruction::AddIf {
                    value,
                    comparison: Condition::GreaterThan,
                    compare_to,
                });
            }
            &["acc", "+", value, "if", "acc", "<", compare_to] => {
                let value: i64 = value.trim().parse().unwrap();
                let compare_to: i64 = compare_to.trim().parse().unwrap();
                program.push(Instruction::AddIf {
                    value,
                    comparison: Condition::LessThan,
                    compare_to,
                });
            }
            &[value, "-", "acc", "if", "acc", ">", compare_to] => {
                let value: i64 = value.trim().parse().unwrap();
                let compare_to: i64 = compare_to.trim().parse().unwrap();
                program.push(Instruction::SubtractFromIf {
                    value,
                    comparison: Condition::GreaterThan,
                    compare_to,
                });
            }
            &[value, "-", "acc", "if", "acc", "<", compare_to] => {
                let value: i64 = value.trim().parse().unwrap();
                let compare_to: i64 = compare_to.trim().parse().unwrap();
                program.push(Instruction::SubtractFromIf {
                    value,
                    comparison: Condition::LessThan,
                    compare_to,
                });
            }
            _ => {}
        }
    }

    program
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Range {
    high: i64,
    low: i64,
}

impl Range {
    fn new(high: i64, low: i64) -> Self {
        Self { high, low }
    }

    fn run(&self, instruction: &Instruction) -> Vec<Self> {
        let mut next = Vec::<Self>::new();
        match instruction {
            Instruction::Add(v) => {
                next.push(Range::new(self.high - v, self.low - v));
            }
            Instruction::SubtractFrom(v) => {
                next.push(Range::new(v - self.low, v - self.high));
            }
            Instruction::AddIf {
                value,
                comparison,
                compare_to,
            } => {
                let high = self.high - value;
                let low = self.low - value;
                if matches!(comparison, Condition::GreaterThan) {
                    if high > *compare_to {
                        next.push(Range::new(high, low.max(*compare_to + 1)));
                    }
                    if self.low <= *compare_to {
                        next.push(Range::new(self.high.min(*compare_to), self.low));
                    }
                } else if matches!(comparison, Condition::LessThan) {
                    if self.high >= *compare_to {
                        next.push(Range::new(self.high, self.low.max(*compare_to)));
                    }

                    if low < *compare_to {
                        next.push(Range::new(high.min(*compare_to - 1), low));
                    }
                }
            }
            Instruction::SubtractFromIf {
                value,
                comparison,
                compare_to,
            } => {
                let high = value - self.low;
                let low = value - self.high;
                if matches!(comparison, Condition::GreaterThan) {
                    if high > *compare_to {
                        next.push(Range::new(high, low.max(*compare_to)));
                    }
                    if self.low <= *compare_to {
                        next.push(Range::new(self.high.min(*compare_to), self.low));
                    }
                } else if matches!(comparison, Condition::LessThan) {
                    if self.high >= *compare_to {
                        next.push(Range::new(self.high, self.low.max(*compare_to)));
                    }

                    if low < *compare_to {
                        next.push(Range::new(high.min(*compare_to), low));
                    }
                }
            }
        }

        next
    }

    fn merge_into(ranges: &mut [Self], out: &mut Vec<Self>) {
        out.clear();
        
        if ranges.is_empty() {
            return;
        }

        ranges.sort_unstable_by_key(|r| r.low);

        out.reserve(ranges.len());
        out.push(ranges[0]);

        for &next in &ranges[1..] {
            let last = out.last_mut().unwrap();
            if next.low <= last.high.saturating_add(1) {
                last.high = last.high.max(next.high);
            } else {
                out.push(next);
            }
        }
    }
}

pub struct Day11 {}

impl Day for Day11 {
    fn day(&self) -> i32 {
        11
    }

    fn part_1(&self, input_root: &Path) -> String {
        let program = parse_input(&input_root.join("day_11.txt"));

        let res = program.into_iter().fold(2026, |acc, i| i.run(acc));

        format!("Location ID for item number 2026: {res}")
    }

    fn part_2(&self, input_root: &Path) -> String {
        let program = parse_input(&input_root.join("day_11.txt"));

        let mut ranges = vec![Range::new(2026, 2026)];
        let mut next = Vec::<Range>::new();
        for instruction in program.iter().rev() {
            next.clear();
            next.reserve(ranges.len() * 2);

            for range in &ranges {
                next.extend(range.run(instruction));
            }

            Range::merge_into(&mut next, &mut ranges);
        }

        let res: i64 = ranges.into_iter().map(|r| (r.high + 1) - r.low).sum();

        format!("Location IDs that have item number 2026: {res}")
    }
}
