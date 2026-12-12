use std::fs::read_to_string;

use crate::Day;

#[derive(Default)]
pub struct Day4;

impl Day for Day4 {
    fn part1(&self) {}

    fn part2(&self) {
        run();
    }
}

pub fn run() {
    let input = read_to_string("res/day4.txt").unwrap().replace(['\n', '\r'], "");

    println!("Costs: {}", min_cost(&input));
}

fn min_cost(line: &str) -> usize {
    let mut current_pattern: &str;
    for i in 1..line.len() {
        current_pattern = &line[0..i];
        if check_pattern(current_pattern, line) {
            return current_pattern.len();
        }
    }

    line.len()
}

fn check_pattern(pattern: &str, line: &str) -> bool {
    let mut mod_pattern = pattern.to_string();

    for (i, char) in line.chars().enumerate() {
        let pattern_index = i % pattern.len();

        let pattern_char = mod_pattern.chars().nth(pattern_index).unwrap();
        if pattern_char == '?' && char != '?' {
            mod_pattern.replace_range(pattern_index..pattern_index + 1, &char.to_string());
        }

        let pattern_char = mod_pattern.chars().nth(pattern_index).unwrap();
        if char != '?' && char != pattern_char {
            return false;
        }
    }
    println!("{} -> {}", mod_pattern, line);
    true
}
