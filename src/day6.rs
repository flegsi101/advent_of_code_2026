use std::fs::read_to_string;

use crate::day6::lights::Lights;

mod light;
mod lights;

pub fn run(disabled: bool) {
    if disabled {
        return;
    }

    let input = read_to_string("res/day6.txt").unwrap();

    let lights: Lights = input.parse().unwrap();
    let grid = lights.build_grid();

    println!("{}", grid.get(grid.height / 2, grid.width / 2))
}
