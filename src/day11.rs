use std::fs::read_to_string;

use crate::day11::Condition::{Gt, Lt};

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

    fn calc(&self, acc: isize) -> isize {
        if let Some((cond, num)) = self.condition {
            if cond == Gt && acc <= num {
                return acc;
            }
            if cond == Lt && acc >= num {
                return acc;
            }
        }
        let neg = if self.neg { -1 } else { 1 };
        (neg * acc) + self.summand
    }
}

pub fn run(disabled: bool) {
    if disabled {
        return;
    }

    let input = read_to_string("res/day11.txt").unwrap();
    let instructions: Vec<Instruction> =
        input.lines().map(|line| Instruction::parse(line)).collect();
    let mut acc = 2026;
    for instruction in instructions {
        acc = instruction.calc(acc);
    }

    println!("{acc}")
}

#[cfg(test)]
mod test {
    use crate::day11::{Condition, Instruction};

    #[test]
    fn test_parse() {
        assert_eq!(
            Instruction::parse("acc = acc + 1"),
            Instruction { neg: false, summand: 1, condition: None }
        );

        assert_eq!(
            Instruction::parse("acc = 1 - acc"),
            Instruction { neg: true, summand: 1, condition: None }
        );

        assert_eq!(
            Instruction::parse("acc = acc + -1 if acc < 1"),
            Instruction { neg: false, summand: -1, condition: Some((Condition::Lt, 1)) }
        );

        assert_eq!(
            Instruction::parse("acc = acc + -1 if acc > 1"),
            Instruction { neg: false, summand: -1, condition: Some((Condition::Gt, 1)) }
        );
    }
}
