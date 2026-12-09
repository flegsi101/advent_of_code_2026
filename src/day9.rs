use std::{
    collections::HashMap,
    fmt::{self, Display},
    fs::read_to_string,
};

#[derive(Debug)]
struct Pcb {
    chars: Vec<char>,
    deduced: HashMap<(isize, isize), char>,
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

        Pcb {
            chars,
            deduced: HashMap::new(),
            width,
            height,
        }
    }

    fn get(&self, row: isize, col: isize) -> Option<char> {
        if row < 0 || row >= self.height || col < 0 || col >= self.width {
            None
        } else {
            self.deduced
                .get(&(row, col))
                .map(|c| c.to_owned())
                .or(Some(self.chars[(row * self.width + col) as usize]))
        }
    }

    fn set_deduced(&mut self, row: isize, col: isize, c: char) {
        self.deduced.insert((row, col), c);
    }

    fn get_neighbours(&self, row: isize, col: isize) -> [Option<char>; 4] {
        let top = self.get(row - 1, col);
        let right = self.get(row, col + 1);
        let bottom = self.get(row + 1, col);
        let left = self.get(row, col - 1);
        [top, right, bottom, left]
    }
}

impl Display for Pcb {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut string = String::new();
        string += &format!("width: {}, height: {}\n", self.width, self.height);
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

pub fn run(disabled: bool) {
    if disabled {
        return;
    }

    let mut pcb = Pcb::read("res/day9.txt");
    println!("{}", pcb);

    let mut did_something = true;
    while did_something {
        did_something = false;

        for row in 0..pcb.height {
            for col in 0..pcb.width {
                let Some(c) = pcb.get(row, col) else {
                    continue;
                };
                if c != '.' {
                    continue;
                }
                let neighbours = pcb.get_neighbours(row, col);
                if let Some(deduced) = deduce_character(neighbours) {
                    did_something = true;
                    pcb.set_deduced(row, col, deduced);
                }
            }
        }

        println!("{}", pcb);
    }

    let print_time = print_time(&pcb);
    println!("print time: {print_time}");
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

fn deduce_character(neighbours: [Option<char>; 4]) -> Option<char> {
    let conn = [
        determine_connectivity(neighbours[0], 0),
        determine_connectivity(neighbours[1], 1),
        determine_connectivity(neighbours[2], 2),
        determine_connectivity(neighbours[3], 3),
    ];

    if conn.iter().filter(|c| **c == 0).count() > 2 {
        None
    } else if (conn[0] == 1 && conn[2] == 1) || (conn[1] == 0 && conn[3] == 0) {
        Some('|')
    } else if (conn[1] == 1 && conn[3] == 1) || (conn[0] == 0 && conn[2] == 0) {
        Some('-')
    } else if (conn[0] == 1 && conn[1] == 1) || (conn[2] == 0 && conn[3] == 0) {
        Some('L')
    } else if (conn[0] == 1 && conn[3] == 1) || (conn[1] == 0 && conn[2] == 0) {
        Some('J')
    } else if (conn[1] == 1 && conn[2] == 1) || (conn[0] == 0 && conn[3] == 0) {
        Some('F')
    } else if (conn[2] == 1 && conn[3] == 1) || (conn[0] == 0 && conn[1] == 0) {
        Some('7')
    } else {
        None
    }
}

fn determine_connectivity(c: Option<char>, rel: u8) -> u8 {
    let Some(character) = c else {
        return 0;
    };
    if '.' == character {
        2
    } else {
        match rel {
            0 => u8::from(matches!(character, '|' | 'F' | '7')),
            1 => u8::from(matches!(character, '-' | 'J' | '7')),
            2 => u8::from(matches!(character, '|' | 'L' | 'J')),
            3 => u8::from(matches!(character, '-' | 'F' | 'L')),
            4_u8..=u8::MAX => 0,
        }
    }
}
