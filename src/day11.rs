use std::{
    cmp::{Reverse, max, min},
    collections::{BinaryHeap, VecDeque},
    fs::read_to_string,
};

use crate::{
    Day,
    day11::Condition::{Gt, Lt},
};

#[derive(Default)]
pub struct Day11;

impl Day for Day11 {
    fn part1(&self) {
        todo!()
    }

    fn part2(&self) {
        run();
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Condition {
    Lt,
    Gt,
}

impl Condition {
    fn parse(text: &str) -> (Condition, isize) {
        let Some(cond) = text.strip_prefix("acc ") else {
            panic!("condition must be of format 'acc (>/<) (num)'")
        };
        if let Some(gt) = cond.strip_prefix("> ")
            && let Ok(num) = gt.parse::<isize>()
        {
            return (Condition::Gt, num);
        }

        if let Some(gt) = cond.strip_prefix("< ")
            && let Ok(num) = gt.parse::<isize>()
        {
            return (Condition::Lt, num);
        }

        panic!("condition must be of format 'acc (>/<) (num)'")
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Instruction {
    neg: bool,
    summand: isize,
    condition: Option<(Condition, isize)>,
}

impl Instruction {
    fn parse(text: &str) -> Instruction {
        let Some(relevant) = text.strip_prefix("acc = ") else {
            panic!("instruction must start with 'acc = ': {}", text);
        };

        let parts: Vec<&str> = relevant.split(" if ").collect();
        let condition = if parts.len() == 2 { Some(Condition::parse(parts[1])) } else { None };

        let mut neg = false;
        let summand;

        if parts[0].starts_with("acc ") {
            let p: Vec<&str> = parts[0].split(" + ").collect();
            summand = p[1].parse().unwrap();
        } else {
            let p: Vec<&str> = parts[0].split(" - ").collect();
            summand = p[0].parse().unwrap();
            neg = true;
        }

        Instruction { neg, summand, condition }
    }

    fn find_possible(
        &self,
        wanted: &BinaryHeap<Reverse<(isize, isize)>>,
    ) -> BinaryHeap<Reverse<(isize, isize)>> {
        let mut options = BinaryHeap::new();

        for range in wanted.iter().map(|r| r.0) {
            if let Some((condition, bound)) = self.condition {
                if let Some(skip) = match condition {
                    Gt => {
                        if range.0 > bound {
                            None
                        } else {
                            Some((range.0, min(range.1, bound)))
                        }
                    }
                    Lt => {
                        if range.1 < bound {
                            None
                        } else {
                            Some((max(range.0, bound), range.1))
                        }
                    }
                } {
                    options.push(Reverse(skip));
                }
            }

            let mut calced = if self.neg {
                (self.summand - range.0, self.summand - range.1)
            } else {
                (range.0 - self.summand, range.1 - self.summand)
            };

            if calced.0 > calced.1 {
                calced = (calced.1, calced.0);
            }

            if let Some((cond, bound)) = self.condition {
                match cond {
                    Gt => {
                        if calced.1 > bound {
                            options.push(Reverse((max(calced.0, bound + 1), calced.1)))
                        }
                    }
                    Lt => {
                        if calced.0 < bound {
                            options.push(Reverse((calced.0, min(calced.1, bound - 1))))
                        }
                    }
                }
            } else {
                options.push(Reverse(calced));
            }
        }

        Self::compress(&mut options)
    }

    fn compress(
        options: &mut BinaryHeap<Reverse<(isize, isize)>>,
    ) -> BinaryHeap<Reverse<(isize, isize)>> {
        let mut compressed = BinaryHeap::new();
        let mut vec = VecDeque::new();
        while let Some(o) = options.pop() {
            vec.push_back(o.0);
        }
        loop {
            let Some(a) = vec.pop_front() else {
                break;
            };
            let Some(b) = vec.pop_front() else {
                compressed.push(Reverse(a));
                break;
            };

            if b.0 - a.1 <= 1 {
                vec.push_front((a.0, max(a.1, b.1)));
            } else {
                compressed.push(Reverse(a));
                vec.push_front(b);
            }
        }

        compressed
    }
}

pub fn run() {
    let input = read_to_string("res/day11.txt").unwrap();
    let mut instructions: Vec<Instruction> =
        input.lines().map(|line| Instruction::parse(line)).collect();

    instructions.reverse();
    let mut options = BinaryHeap::new();
    options.push(Reverse((2026, 2026)));
    for i in 0..instructions.len() {
        let instruction = &instructions[i];
        options = instruction.find_possible(&options);
    }

    let sum: usize = options
        .iter()
        .map(|r| r.0)
        .map(|r| if r.0 == r.1 { 1 } else { r.0.abs_diff(r.1) + 1 })
        .sum();
    println!("{sum}");
}
