mod button;

use std::collections::{HashSet, VecDeque};

use crate::{Day, day05::button::Button};

#[derive(Default)]
pub struct Day5;

impl Day for Day5 {
    fn part1(&self) {}

    fn part2(&self) {
        run();
    }
}

pub fn run() {
    println!("--- Day 5: Rhythmic Factory ---");

    let buttons: Vec<Button> = "[6] [*8] [9] [oct] [bksp] [*9] [/3] [0->5] [1->9]"
        .split(" ")
        .map(|text| text.parse().unwrap())
        .collect();

    let mut visited: HashSet<usize> = HashSet::new();
    let mut queue: VecDeque<usize> = VecDeque::new();

    queue.push_back(0);

    while let Some(current) = queue.pop_front() {
        for button in buttons.iter() {
            let num = button.press(&current);
            if visited.insert(num) {
                queue.push_front(num);
            }
        }
    }

    println!("{}", visited.iter().sum::<usize>())
}
