use std::{cmp::min, collections::HashSet, fs::read_to_string};

use crate::Day;

#[derive(Default)]
pub struct Day3;

impl Day for Day3 {
    fn part1(&self) {}

    fn part2(&self) {
        run();
    }
}

struct Map {
    width: usize,
    height: usize,
    data: Vec<char>,
}

impl Map {
    fn new(width: usize, height: usize) -> Self {
        Self { width: width, height: height, data: vec![char::default(); width * height] }
    }

    fn set(&mut self, row: usize, col: usize, value: char) -> Result<(), String> {
        self.validate_pos(row, col)?;
        let index = self.index(row, col);
        self.data[index] = value;
        Ok(())
    }

    fn get(&self, row: usize, col: usize) -> Result<char, String> {
        self.validate_pos(row, col)?;
        return Ok(self.data[self.index(row, col)]);
    }

    fn index(&self, row: usize, col: usize) -> usize {
        return row * self.width + col;
    }

    fn validate_pos(&self, row: usize, col: usize) -> Result<(), String> {
        if row >= self.height {
            return Err(format!("row {} is out of bounds", row));
        }
        if col >= self.width {
            return Err(format!("col {} is out of bounds", col));
        }
        Ok(())
    }
}

fn run() {
    println!("--- Day 3: Foggy Forest ---");

    let input = read_to_string("res/day3/input.txt").unwrap();
    let lines: Vec<_> = input.lines().collect();
    let width = lines[0].len();
    let height = lines.len();
    println!("size: {}/{}", width, height);

    let mut map = Map::new(width, height);
    for (row, line) in lines.iter().enumerate() {
        for (col, char) in line.chars().enumerate() {
            map.set(row, col, char).unwrap()
        }
    }

    let mut squares = HashSet::new();
    for row in 0..(height - 2) {
        for col in 0..(width - 2) {
            if map.get(row, col).unwrap() != '#' {
                continue;
            };

            let max_size = min(height, width);
            for size in 1..max_size {
                for gradient in -(size as isize)..(size as isize) {
                    if let Ok(Some(coords)) =
                        is_square(&map, row as isize, col as isize, size as isize, gradient)
                    {
                        squares.insert(coords);
                    }
                }
            }
        }
    }
    println!("Squares {}", squares.len());
}

fn is_square(
    map: &Map,
    row: isize,
    col: isize,
    size: isize,
    gradient: isize,
) -> Result<Option<[usize; 4]>, String> {
    let mut values: [char; 3] = ['.', '.', '.'];

    let distance = size as isize - gradient.abs();

    // top-right
    let tr_row = row - gradient;
    let tr_col = col + distance;
    if tr_row < 0 || tr_col < 0 {
        return Ok(None);
    }
    values[0] = map.get(tr_row as usize, tr_col as usize)?;

    // bottom-right
    let br_row = tr_row + distance;
    let br_col = tr_col + gradient;
    if br_row < 0 || br_col < 0 {
        return Ok(None);
    }
    values[1] = map.get(br_row as usize, br_col as usize)?;

    // bottom-left
    let bl_row = br_row + gradient;
    let bl_col = br_col - distance;
    if bl_row < 0 || bl_col < 0 {
        return Ok(None);
    }
    values[2] = map.get(bl_row as usize, bl_col as usize)?;

    if values == ['#', '#', '#'] {
        let mut indices = [
            map.index(row as usize, col as usize),
            map.index(tr_row as usize, tr_col as usize),
            map.index(br_row as usize, br_col as usize),
            map.index(bl_row as usize, bl_col as usize),
        ];
        indices.sort();
        Ok(Some(indices))
    } else {
        Ok(None)
    }
}
