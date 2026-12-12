use std::{
    fmt::{self, Display},
    fs::read_to_string,
};

use crate::{
    Day,
    day09::{
        Connectivity::Required,
        Validity::{Invalid, Match, Possible},
    },
};

#[derive(Default)]
pub struct Day9;

impl Day for Day9 {
    fn part1(&self) {
        todo!()
    }

    fn part2(&self) {
        run();
    }
}

#[derive(Debug, PartialEq, PartialOrd)]
enum Connectivity {
    Closed,
    Required,
    Open,
}

impl From<&bool> for Connectivity {
    fn from(value: &bool) -> Self {
        if *value { Self::Required } else { Self::Closed }
    }
}

struct Connections {
    top: Connectivity,
    right: Connectivity,
    bottom: Connectivity,
    left: Connectivity,
}

impl Connections {
    fn new(neighbours: &[Option<char>; 4]) -> Connections {
        Connections {
            top: Connections::determine_connectivity(neighbours[0], 0),
            right: Connections::determine_connectivity(neighbours[1], 1),
            bottom: Connections::determine_connectivity(neighbours[2], 2),
            left: Connections::determine_connectivity(neighbours[3], 3),
        }
    }

    fn determine_connectivity(c: Option<char>, rel: u8) -> Connectivity {
        let Some(character) = c else {
            return Connectivity::Closed;
        };
        if '.' == character {
            Connectivity::Open
        } else {
            match rel {
                0 => Connectivity::from(&matches!(character, '|' | 'F' | '7')),
                1 => Connectivity::from(&matches!(character, '-' | 'J' | '7')),
                2 => Connectivity::from(&matches!(character, '|' | 'L' | 'J')),
                3 => Connectivity::from(&matches!(character, '-' | 'F' | 'L')),
                4_u8..=u8::MAX => Connectivity::Closed,
            }
        }
    }

    fn count_closed(&self) -> usize {
        let mut blocked = 0;
        if self.top == Connectivity::Closed {
            blocked += 1;
        }
        if self.right == Connectivity::Closed {
            blocked += 1;
        }
        if self.bottom == Connectivity::Closed {
            blocked += 1;
        }
        if self.left == Connectivity::Closed {
            blocked += 1;
        }
        blocked
    }

    fn is_valid(&self, c: &char) -> bool {
        if self.count_closed() > 2 {
            false
        } else {
            match c {
                '|' => {
                    self.top >= Required
                        && self.right != Required
                        && self.bottom >= Required
                        && self.left != Required
                }
                '-' => {
                    self.top != Required
                        && self.right >= Required
                        && self.bottom != Required
                        && self.left >= Required
                }
                'L' => {
                    self.top >= Required
                        && self.right >= Required
                        && self.bottom != Required
                        && self.left != Required
                }
                'J' => {
                    self.top >= Required
                        && self.right != Required
                        && self.bottom != Required
                        && self.left >= Required
                }
                'F' => {
                    self.top != Required
                        && self.right >= Required
                        && self.bottom >= Required
                        && self.left != Required
                }
                '7' => {
                    self.top != Required
                        && self.right != Required
                        && self.bottom >= Required
                        && self.left >= Required
                }
                _ => false,
            }
        }
    }
}

#[derive(PartialEq)]
enum Validity {
    Invalid,
    Possible,
    Match,
}

struct Cell {
    value: char,
    top: Option<char>,
    right: Option<char>,
    bottom: Option<char>,
    left: Option<char>,
}

impl Cell {
    fn check_char(&self, check: &char) -> Validity {
        let must_connect_top = self.top.is_some_and(|c| matches!(c, '|' | '7' | 'F'));
        let must_connect_right = self.right.is_some_and(|c| matches!(c, '-' | '7' | 'J'));
        let must_connect_bottom = self.bottom.is_some_and(|c| matches!(c, '|' | 'L' | 'J'));
        let must_connect_left = self.left.is_some_and(|c| matches!(c, '-' | 'L' | 'F'));

        if (u8::from(must_connect_top)
            + u8::from(must_connect_right)
            + u8::from(must_connect_bottom)
            + u8::from(must_connect_left))
            > 2
        {
            return Invalid;
        }

        let is_top_blocked = self.top.is_none_or(|c| matches!(c, '#' | '-' | 'L' | 'J'));
        let is_right_blocked = self.right.is_none_or(|c| matches!(c, '#' | '|' | 'L' | 'F'));
        let is_bottom_blocked = self.bottom.is_none_or(|c| matches!(c, '#' | '-' | '7' | 'F'));
        let is_left_blocked = self.left.is_none_or(|c| matches!(c, '#' | '|' | '7' | 'J'));

        match check {
            '|' => {
                if (is_right_blocked && is_left_blocked)
                    || (must_connect_top && must_connect_bottom)
                {
                    Match
                } else if !is_top_blocked && !is_bottom_blocked {
                    Possible
                } else {
                    Invalid
                }
            }
            '-' => {
                if (is_top_blocked && is_bottom_blocked)
                    || (must_connect_right && must_connect_left)
                {
                    Match
                } else if !is_right_blocked && !is_left_blocked {
                    Possible
                } else {
                    Invalid
                }
            }
            'F' => {
                if (is_top_blocked && is_left_blocked)
                    || (must_connect_right && must_connect_bottom)
                {
                    Match
                } else if !is_right_blocked && !is_bottom_blocked {
                    Possible
                } else {
                    Invalid
                }
            }
            '7' => {
                if (is_top_blocked && is_right_blocked)
                    || (must_connect_left && must_connect_bottom)
                {
                    Match
                } else if !is_bottom_blocked && !is_left_blocked {
                    Possible
                } else {
                    Invalid
                }
            }
            'L' => {
                if (is_bottom_blocked && is_left_blocked)
                    || (must_connect_top && must_connect_right)
                {
                    Match
                } else if !is_top_blocked && !is_right_blocked {
                    Possible
                } else {
                    Invalid
                }
            }
            'J' => {
                if (is_right_blocked && is_bottom_blocked)
                    || (must_connect_top && must_connect_left)
                {
                    Match
                } else if !is_top_blocked && !is_left_blocked {
                    Possible
                } else {
                    Invalid
                }
            }
            _ => Invalid,
        }
    }
}

#[derive(Debug, Clone)]
struct Pcb {
    chars: Vec<char>,
    width: isize,
    height: isize,
}

impl Pcb {
    fn read(path: &str) -> Pcb {
        let mut width = 0 as isize;
        let mut height = 0 as isize;
        let mut chars: Vec<char> = Vec::new();

        let input = read_to_string(path).unwrap();
        for line in input.lines() {
            let mut line_chars: Vec<char> = line.chars().collect();
            if width == 0 {
                width = line_chars.len() as isize;
            }
            chars.append(&mut line_chars);
            height += 1;
        }

        Pcb { chars, width, height }
    }

    fn get(&self, row: isize, col: isize) -> Option<char> {
        if row < 0 || row >= self.height || col < 0 || col >= self.width {
            None
        } else {
            Some(self.chars[(row * self.width + col) as usize])
        }
    }

    fn get_cell(&self, row: isize, col: isize) -> Option<Cell> {
        Some(Cell {
            value: self.get(row, col)?,
            top: self.get(row - 1, col),
            right: self.get(row, col + 1),
            bottom: self.get(row + 1, col),
            left: self.get(row, col - 1),
        })
    }

    fn set(&mut self, row: isize, col: isize, c: char) -> Result<(), ()> {
        if row < 0 || row >= self.height || col < 0 || col >= self.width {
            Err(())
        } else {
            self.chars[(row * self.width + col) as usize] = c;
            Ok(())
        }
    }

    fn get_neighbours(&self, row: isize, col: isize) -> [Option<char>; 4] {
        let top = self.get(row - 1, col);
        let right = self.get(row, col + 1);
        let bottom = self.get(row + 1, col);
        let left = self.get(row, col - 1);
        [top, right, bottom, left]
    }

    fn first_broken(&self) -> Option<(isize, isize)> {
        for row in 0..self.height {
            for col in 0..self.width {
                if self.get(row, col).is_some_and(|c| c == '.') {
                    return Some((row, col));
                }
            }
        }
        None
    }

    fn count_broken(&self) -> usize {
        self.chars.iter().filter(|c| **c == '.').count()
    }
}

impl Display for Pcb {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut string = String::from("\n");
        for row in 0..self.height {
            let mut line = String::new();
            for col in 0..self.width {
                line += &self.get(row, col).unwrap().to_string();
            }
            string += &line;
            string += "\n";
        }
        write!(f, "{string}")
    }
}

pub fn run() {
    let mut pcb = Pcb::read("res/day9.txt");
    loop {
        let before = pcb.count_broken();
        for r in 0..pcb.height {
            for c in 0..pcb.width {
                fill_exact(&mut pcb, r, c).unwrap();
            }
        }
        if pcb.count_broken() == before {
            break;
        }
    }

    let Some(completed) = fill_remaining(&mut pcb, 0) else {
        println!("could not completly fill");
        return;
    };
    pcb = completed;
    println!("{pcb}");

    let print_time = print_time(&pcb);
    println!("print time: {print_time}");
}

fn fill_remaining(base: &Pcb, level: usize) -> Option<Pcb> {
    let (row, col) = base.first_broken().unwrap();
    for guess in ['|', '-', 'L', 'J', 'F', '7'] {
        let connections = Connections::new(&base.get_neighbours(row, col));
        if !connections.is_valid(&guess) {
            continue;
        }

        let mut pcb = base.clone();
        pcb.set(row, col, guess).unwrap();

        let filled = fill_exact(&mut pcb, row, col);
        if filled.is_err() {
            continue;
        };

        if pcb.count_broken() > 0 {
            let filled = fill_remaining(&pcb, level + 1);
            if filled.is_none() {
                continue;
            };
            pcb = filled.unwrap();
        }

        if pcb.count_broken() == 0 && validate_circuit(&pcb) {
            return Some(pcb);
        } else {
            continue;
        }
    }

    None
}

fn fill_exact(pcb: &mut Pcb, row: isize, col: isize) -> Result<(), String> {
    let chars = vec!['|', '-', 'F', '7', 'L', 'J'];

    let mut to_check: Vec<(isize, isize)> = vec![(row, col)];
    let mut edited: Vec<(isize, isize)> = Vec::new();

    if let Some(get) = pcb.get(row, col)
        && get != '.'
    {
        for (nr, nc) in [(row - 1, col), (row, col + 1), (row + 1, col), (row, col - 1)] {
            to_check.push((nr, nc));
        }
    }

    while let Some((r, c)) = to_check.pop() {
        let Some(cell) = pcb.get_cell(r, c) else {
            continue;
        };
        if cell.value != '.' {
            continue;
        }
        let mut candidates = 0;
        for check in chars.iter() {
            match cell.check_char(check) {
                Match => {
                    pcb.set(r, c, *check).unwrap();
                    edited.push((r, c));
                    for (nr, nc) in [(r - 1, c), (r, c + 1), (r + 1, c), (r, c - 1)] {
                        to_check.push((nr, nc));
                    }
                    candidates += 1;
                    break;
                }
                Possible => candidates += 1,
                Invalid => {}
            }
        }
        if candidates == 0 {
            return Err(format!("no candidates for {r},{c}"));
        }
    }

    for e in edited {
        if pcb.count_broken() > 0 && ring_length(pcb, e) > 0 {
            return Err(format!("detected loop"));
        }
    }

    Ok(())
}

fn print_time(pcb: &Pcb) -> isize {
    let mut sum = 0;
    for row in 0..pcb.height {
        for col in 0..pcb.width {
            let Some(c) = pcb.get(row, col) else {
                continue;
            };
            let base = match c {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            };
            let position_factor = 1 + row + 1000 * col;
            sum += base * position_factor;
        }
    }
    sum
}

fn validate_circuit(pcb: &Pcb) -> bool {
    let obscured = pcb.chars.iter().filter(|c| **c == '#').count();
    let expected_loop_size = pcb.chars.len() - obscured;
    let first = pcb.chars.iter().position(|c| *c != '#').unwrap() as isize;
    ring_length(pcb, (first / pcb.width, first % pcb.width)) == expected_loop_size
}

fn ring_length(pcb: &Pcb, start: (isize, isize)) -> usize {
    let idx = |row: isize, col: isize| (row * pcb.width + col).unsigned_abs();

    let mut visited = vec![false; pcb.chars.len()];
    let mut visited_count = 0;

    let mut next = start;
    loop {
        let (row, col) = next;
        visited[idx(row, col)] = true;
        visited_count += 1;

        let current = pcb.get_cell(row as isize, col as isize).unwrap();

        if current.top.is_some_and(|c| is_connected(&current.value, &c, 0)) {
            let n = (row - 1, col);
            if !visited[idx(row - 1, col)] {
                next = n;
                continue;
            }
        }

        if current.right.is_some_and(|c| is_connected(&current.value, &c, 1)) {
            let n = (row, col + 1);
            if !visited[idx(row, col + 1)] {
                next = n;
                continue;
            }
        }

        if current.bottom.is_some_and(|c| is_connected(&current.value, &c, 2)) {
            let n = (row + 1, col);
            if !visited[idx(row + 1, col)] {
                next = n;
                continue;
            }
        }

        if current.left.is_some_and(|c| is_connected(&current.value, &c, 3)) {
            let n = (row, col - 1);
            if !visited[idx(row, col - 1)] {
                next = n;
                continue;
            }
        }

        break;
    }

    let dirs = [(-1, 0), (0, 1), (1, 0), (0, -1)];
    let last = pcb.get(next.0, next.1).unwrap();
    let first = pcb.get(start.0, start.1).unwrap();
    if visited_count > 2
        && dirs.iter().enumerate().any(|(d, (dr, dc))| {
            (next.0 + dr, next.1 + dc) == start && is_connected(&last, &first, d)
        })
    {
        return visited_count;
    }

    0
}

fn is_connected(a: &char, b: &char, dir: usize) -> bool {
    match a {
        '|' => match dir {
            0 => connected_top(b),
            2 => connected_bottom(b),
            _ => false,
        },
        '-' => match dir {
            1 => connected_right(b),
            3 => connected_left(b),
            _ => false,
        },
        'F' => match dir {
            1 => connected_right(b),
            2 => connected_bottom(b),
            _ => false,
        },
        '7' => match dir {
            2 => connected_bottom(b),
            3 => connected_left(b),
            _ => false,
        },
        'L' => match dir {
            0 => connected_top(b),
            1 => connected_right(b),
            _ => false,
        },
        'J' => match dir {
            0 => connected_top(b),
            3 => connected_left(b),
            _ => false,
        },
        _ => false,
    }
}

fn connected_top(b: &char) -> bool {
    matches!(b, '|' | 'F' | '7')
}

fn connected_right(b: &char) -> bool {
    matches!(b, '-' | '7' | 'J')
}

fn connected_bottom(b: &char) -> bool {
    matches!(b, '|' | 'L' | 'J')
}

fn connected_left(b: &char) -> bool {
    matches!(b, '-' | 'L' | 'F')
}
