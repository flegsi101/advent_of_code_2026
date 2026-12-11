use crate::{
    day10::Content::{Crystal, Path, Robot, Shelter},
    utils::grid::{Cell, Coords, Grid},
};
use std::fs::read_to_string;

type Region = Grid<Content>;
type Field = Cell<Content>;

impl Region {
    fn print(&self) -> String {
        let mut result = String::new();
        for y in 0..self.height as isize {
            for x in 0..self.width as isize {
                result += self[&Coords::new(x, y)].to_string()
            }
            result += "\n";
        }
        result
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Content {
    Crystal,
    Path,
    Shelter,
    Robot,
}

impl From<char> for Content {
    fn from(value: char) -> Self {
        match value {
            '#' => Crystal,
            '.' => Path,
            'S' => Shelter,
            '@' => Robot,
            _ => panic!("invalid field '{value}'"),
        }
    }
}

impl Content {
    fn to_string(&self) -> &str {
        match self {
            Crystal => "#",
            Path => ".",
            Shelter => "S",
            Robot => "@",
        }
    }
}

pub fn run(disabled: bool) {
    if disabled {
        return;
    }

    let regions = read_input("res/day10.txt");
    let result: usize = regions.iter().map(|r| fewest_instructions_for_region(&r)).product();
    println!("result: {result}");
}

fn read_input(path: &str) -> Vec<Region> {
    let mut regions: Vec<Region> = Vec::new();
    let input = read_to_string(path).unwrap();

    let mut region: Vec<&str> = Vec::new();
    for line in input.lines() {
        if line.is_empty() {
            regions.push(region_from_lines(&region));
            region = Vec::new();
        } else {
            region.push(line);
        }
    }
    regions.push(region_from_lines(&region));
    regions
}

fn region_from_lines(lines: &Vec<&str>) -> Region {
    let width = lines[0].len();
    let height = lines.len();
    let chars: Vec<Content> =
        lines.iter().copied().flat_map(|line| line.chars().map(|c| Content::from(c))).collect();
    Region::new(width, height, chars)
}

fn fewest_instructions_for_region(region: &Region) -> usize {
    println!("find fewest instructions for region:\n{}", region.print());
    let robots: Vec<Field> = region.into_iter().filter(|c| c.content == Robot).collect();
    println!("robots: {:?}", robots);
    robots.iter().map(|c| fewest_instructions_for_robot(c.coords, region).unwrap()).sum()
}

fn fewest_instructions_for_robot(start: Coords, region: &Region) -> Option<usize> {
    println!("find fewest instructions for robot {},{}", start.x, start.y);
    let region_idx = |coords: Coords| coords.to_idx(region.width);

    let mut steps: Vec<usize> = vec![0; region.size()];

    let mut on_next: Vec<Coords> =
        start.adjacent().iter().filter(|c| region[c] == Path).copied().collect();
    on_next.iter().for_each(|c| steps[region_idx(*c)] = 1);

    while let Some(coords) = on_next.pop() {
        let current_steps = steps[region_idx(coords)];
        for next in coords.adjacent() {
            if steps[region_idx(next)] > 0 {
                continue;
            } else if region[&next] == Shelter {
                return Some(current_steps + 1);
            } else if region[&next] == Path {
                steps[region_idx(next)] = current_steps + 1;
                on_next.push(next);
            }
        }
    }

    None
}
