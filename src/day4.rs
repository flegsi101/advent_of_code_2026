use std::fs::read_to_string;

pub fn run(disabled: bool) {
    if disabled {
        return;
    }

    let input = read_to_string("res/day4.txt").unwrap();
    let mut total_costs = 0;
    for line in input.lines() {
        total_costs += min_cost(line);
    }

    println!("Costs: {}", total_costs)
}

fn min_cost(line: &str) -> usize {
    let mut current_pattern: &str;
    for i in 1..line.len() {
        current_pattern = &line[0..i];
        if check_pattern(current_pattern, line) {
            return current_pattern.len();
        }
    }

    line.len()
}

fn check_pattern(pattern: &str, line: &str) -> bool {
    let mut mod_pattern = pattern.to_string();

    for (i, char) in line.chars().enumerate() {
        let pattern_index = i % pattern.len();

        let pattern_char = mod_pattern.chars().nth(pattern_index).unwrap();
        if pattern_char == '?' && char != '?' {
            mod_pattern.replace_range(pattern_index..pattern_index + 1, &char.to_string());
        }

        let pattern_char = mod_pattern.chars().nth(pattern_index).unwrap();
        if char != '?' && char != pattern_char {
            return false;
        }
    }
    println!("{} -> {}", mod_pattern, line);
    true
}
