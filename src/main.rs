mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;
mod day07;
mod day08;
mod day09;
mod day10;
mod day11;
mod day12;
mod utils;

use crate::{
    day01::Day1, day02::Day2, day03::Day3, day04::Day4, day05::Day5, day06::Day6, day07::Day7,
    day08::Day8, day09::Day9, day10::Day10, day11::Day11, day12::Day12,
};
use std::env;

trait Day: Default {
    fn part1(&self);
    fn part2(&self);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let day = args[1].parse::<usize>().unwrap();
    let part = args[2].parse::<usize>().unwrap();

    match day {
        1 => execute_part(&Day1::default(), part),
        2 => execute_part(&Day2::default(), part),
        3 => execute_part(&Day3::default(), part),
        4 => execute_part(&Day4::default(), part),
        5 => execute_part(&Day5::default(), part),
        6 => execute_part(&Day6::default(), part),
        7 => execute_part(&Day7::default(), part),
        8 => execute_part(&Day8::default(), part),
        9 => execute_part(&Day9::default(), part),
        10 => execute_part(&Day10::default(), part),
        11 => execute_part(&Day11::default(), part),
        12 => execute_part(&Day12::default(), part),
        _ => panic!("invalid day: {day}"),
    };
}

fn execute_part(day: &impl Day, part: usize) {
    match part {
        1 => day.part1(),
        2 => day.part2(),
        _ => panic!("invalid part {part}"),
    }
}
