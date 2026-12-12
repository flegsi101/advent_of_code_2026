use crate::Day;

#[derive(Default)]
pub struct Day8;

impl Day for Day8 {
    fn part1(&self) {
        todo!()
    }

    fn part2(&self) {
        run();
    }
}

pub fn run() {
    let password = dbg!(generate("vpfbcgqd", 1400 + 100000000000000, 16));
    println!("{password}");
}

fn generate(seed: &str, start: usize, length: usize) -> String {
    (0..length).into_iter().map(|i| get_char_for_position(seed, start - 1 + i)).collect()
}

fn get_char_for_position(seed: &str, pos: usize) -> char {
    let chars: Vec<char> = seed.chars().collect();
    if pos < chars.len() {
        chars[pos]
    } else {
        let (i, end) = iteration_info(pos, chars.len());

        let pi = (pos as isize - end as isize) * -1;
        let si = i as isize - 1 + pi;
        get_char_for_position(seed, si as usize)
    }
}

fn iteration_info(pos: usize, len: usize) -> (usize, usize) {
    let mut i = 0;
    let mut p = len - 1;
    while p + i < pos {
        p += i;
        i += 1;
    }
    (i, p + i)
}
