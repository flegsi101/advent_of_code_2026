use std::{collections::HashMap, fs::read_to_string};

use crate::{Day, day06::lights::Lights};

mod light;
mod lights;

#[derive(Default)]
pub struct Day6;

impl Day for Day6 {
    fn part1(&self) {}

    fn part2(&self) {
        run();
    }
}

pub fn run() {
    let input = read_to_string("res/day6.txt").unwrap();

    let lights: Lights = input.parse().unwrap();
    let grid = lights.build_grid();

    println!("{}", grid.get(grid.height / 2, grid.width / 2));

    let mut coords: HashMap<usize, (isize, isize)> = HashMap::new();

    for (r, row) in grid.data.iter().enumerate() {
        for (c, light) in row.iter().copied().enumerate() {
            if [1, 2, 3, 2026].contains(&light) {
                println!("{light} -> {r}/{c}");
                coords.insert(light, (r as isize, c as isize));
            }
        }
    }

    let mut rotation = 0;
    while !check_rotation(&coords) && rotation < 4 {
        rotation += 1;
        println!("\nrotation {rotation}");

        let mut new_coords: HashMap<usize, (isize, isize)> = HashMap::new();
        for key in coords.keys().copied() {
            let (r, c) = coords.get(&key).unwrap().to_owned();
            new_coords.insert(key, (c, -r));
        }

        for (k, (r, c)) in &new_coords {
            println!("{k} -> {r}/{c}");
        }

        let (x, y) = get_offset(new_coords.get(&1).unwrap().to_owned());
        println!("offset {x}/{y}");
        for k in coords.keys() {
            let (r, c) = new_coords.get_mut(k).unwrap().to_owned();
            new_coords.insert(k.to_owned(), (r + x, c + y));
        }

        for (k, (r, c)) in &new_coords {
            println!("{k} -> {r}/{c}");
        }

        coords = new_coords;
    }
}

fn check_rotation(coords: &HashMap<usize, (isize, isize)>) -> bool {
    let coords1 = coords.get(&1).unwrap();
    let coords2 = coords.get(&2).unwrap();
    let coords3 = coords.get(&3).unwrap();
    coords1.0 == 47
        && coords1.1 == 30
        && coords2.0 == 29
        && coords2.1 == 59
        && coords3.0 == 56
        && coords3.1 == 35
}

fn get_offset(coords1: (isize, isize)) -> (isize, isize) {
    (47 - coords1.0, 30 - coords1.1)
}
