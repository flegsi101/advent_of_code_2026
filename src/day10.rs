use crate::{
    Day,
    day10::Content::{Crystal, Path, Robot, Shelter},
    utils::grid::{Cell, Coords, Grid},
};
use std::collections::VecDeque;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    fs::read_to_string,
};

#[derive(Default)]
pub struct Day10;

impl Day for Day10 {
    fn part1(&self) {
        todo!()
    }

    fn part2(&self) {
        run();
    }
}

type Region = Grid<Content>;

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

pub fn run() {
    let regions = read_input("res/day10.txt");
    let result: usize = regions.iter().map(|r| fewest_instructions_for_region(&r)).product();
    println!("result: {result}");

    println!("\n{} Part 2 {}", "=".repeat(10), "=".repeat(10));

    let broadcast: usize =
        regions.iter().map(|r| fewest_instructions_for_region_broadcast(&r)).product();
    println!("result: {}", broadcast);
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
    let robots: Vec<Cell<Content>> = region.into_iter().filter(|c| c.content == Robot).collect();
    println!("robots: {:?}", robots);
    robots.iter().map(|c| fewest_instructions_for_robot(c.coords, region).unwrap()).sum()
}

fn fewest_instructions_for_robot(start: Coords, region: &Region) -> Option<usize> {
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

fn fewest_instructions_for_region_broadcast(region: &Region) -> usize {
    println!("find by boradcast for:\n{}", region.print());

    let target: Vec<Coords> =
        region.cells().filter(|c| c.content == Shelter).map(|c| c.coords).collect();

    let start: Vec<Coords> =
        region.cells().filter(|c| c.content == Robot).map(|c| c.coords).collect();

    let distances = build_distances(region);
    let estimate = |robots: &Vec<Coords>| robots.iter().filter_map(|r| distances[r]).max().unwrap();

    let mut visited: HashMap<Vec<Coords>, usize> = HashMap::new();
    let mut open = BinaryHeap::new();

    let directions: [&dyn Fn(&Coords) -> Option<Coords>; 4] = [
        &|c| c.up_save(1),
        &|c| c.right_save(1, &(region.width as isize)),
        &|c| c.down_save(1, &(region.height as isize)),
        &|c| c.left_save(1),
    ];

    visited.insert(start.clone(), max_distance(&start, &distances));
    directions
        .iter()
        .map(|d| move_robots(&start, d, region))
        .map(|r| Reverse((max_distance(&r, &distances), 1, r.clone())))
        .for_each(|o| open.push(o));

    while let Some(Reverse((_, steps, robots))) = open.pop() {
        if visited.get(&robots).is_some_and(|s| s < &steps) {
            continue;
        }

        if robots == target {
            return steps;
        }

        for moved in directions.iter().map(|d| move_robots(&robots, d, region)) {
            let moved_steps = steps + 1;
            if visited.get(&moved).is_none_or(|&s| s > moved_steps) {
                visited.insert(moved.clone(), moved_steps);
                open.push(Reverse((moved_steps + estimate(&robots), moved_steps, moved)));
            }
        }
    }

    panic!("no solution found")
}

fn max_distance(robots: &Vec<Coords>, distances: &Grid<Option<usize>>) -> usize {
    robots.iter().map(|r| distances[r].unwrap()).max().unwrap()
}

fn build_distances(region: &Region) -> Grid<Option<usize>> {
    let mut grid: Grid<Option<usize>> = Grid::by(region.width, region.height, None);
    let mut queue: VecDeque<Coords> = VecDeque::new();

    for field in region.cells().filter(|f| f.content == Shelter) {
        queue.push_back(field.coords);
        grid[&field.coords] = Some(0);
    }

    while let Some(pos) = queue.pop_front() {
        let current_distance = grid[&pos].unwrap();
        for next in pos.adjacent() {
            if let Some(c) = region.get(next)
                && (c == Path || c == Robot)
            {
                let next_distance = grid[&next];
                if next_distance.is_none_or(|d| d > current_distance + 1) {
                    grid[&next] = Some(current_distance + 1);
                    queue.push_back(next);
                }
            }
        }
    }

    grid
}

fn move_robots(
    robots: &Vec<Coords>,
    dir: impl Fn(&Coords) -> Option<Coords>,
    region: &Region,
) -> Vec<Coords> {
    let mut moved: Vec<Coords> = Vec::new();
    for robot in robots {
        if let Some(r) = dir(robot)
            && (r.x != robot.x || r.y != robot.y)
            && region[&r] != Crystal
            && !robots.contains(&r)
        {
            moved.push(r);
        } else {
            moved.push(*robot);
        }
    }

    moved
}
