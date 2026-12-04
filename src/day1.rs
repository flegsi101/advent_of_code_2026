use std::{collections::HashMap, fs::read_to_string};

pub fn run(disabled: bool) {
    if disabled {
        return;
    }
    println!("--- Day 1: Dusty Shed ---");
    part1();
    part2();
}

fn part1() {
    let input = read_to_string("res/day1/input.txt").unwrap();
    let mut ids = HashMap::new();
    for line in input.lines() {
        *ids.entry(line).or_insert(0) += 1;
    }

    let mut values: Vec<_> = ids.iter().collect();
    values.sort_by(|a, b| a.1.cmp(b.1).reverse());

    let result = values[0].0.parse::<u32>().unwrap()
        * values[1].0.parse::<u32>().unwrap()
        * values[2].0.parse::<u32>().unwrap();
    println!("Part 1: {}", result);
}

fn part2() {
    let input = read_to_string("res/day1/input.txt").unwrap();
    let mut ids = HashMap::new();
    for line in input.lines() {
        *ids.entry(line).or_insert(0) += 1;
    }

    let mut values: Vec<_> = ids.iter().collect();
    values.sort_by(|a, b| a.1.cmp(b.1));

    let result = values[0].0.parse::<u32>().unwrap()
        * values[1].0.parse::<u32>().unwrap()
        * values[2].0.parse::<u32>().unwrap();
    println!("Part 2: {}", result);
}
