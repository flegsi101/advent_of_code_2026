use std::fs::read_to_string;

use crate::Day;

const WAYPOINTS: &str = "roygbv";

#[derive(Default)]
pub struct Day2;

impl Day for Day2 {
    fn part1(&self) {}

    fn part2(&self) {
        run();
    }
}

fn run() {
    println!("--- Day 2: Fulminating Farmland ---");

    println!("Part 1");

    let program = read_to_string("res/day2/input.txt").unwrap();
    let mut steps: Vec<_> = program.chars().into_iter().collect();

    println!("Distance {}", total_distance(&steps));

    println!("Part 2");

    steps.sort_by_key(|x| match x {
        'r' => 0,
        'v' => 1,
        'b' => 2,
        'g' => 3,
        'y' => 4,
        'o' => 5,
        _ => -1,
    });

    println!("Distance {}", total_distance(&steps));
}

fn total_distance(steps: &Vec<char>) -> isize {
    let mut total = 0;
    let mut current_step = 'r';
    for next_step in steps {
        total += next_distance(&current_step, &next_step);
        current_step = next_step.to_owned();
    }
    return total;
}

fn next_distance(current: &char, next: &char) -> isize {
    let current_index = WAYPOINTS.find(current.to_owned()).unwrap();
    let next_index = WAYPOINTS.find(next.to_owned()).unwrap();
    let distance = next_index.checked_signed_diff(current_index).unwrap();
    if distance <= 0 {
        return distance + 6;
    }
    return distance;
}
