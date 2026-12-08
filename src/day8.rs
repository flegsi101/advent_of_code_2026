pub fn run(disabled: bool) {
    if disabled {
        return;
    }

    let password = dbg!(generate("vpfbcgqd", 1400, 16));
    println!("{password}");
}

fn generate(seed: &str, start: usize, length: usize) -> String {
    let required_lenght = start + length;
    let mut chars: Vec<char> = seed.chars().collect();

    let mut iteration = 1;
    while chars.len() < required_lenght {
        let sub_start = iteration - 1;
        let sub_end = sub_start + iteration;
        let mut append: Vec<char> = chars[sub_start..sub_end].to_vec();
        append.reverse();
        chars.append(&mut append);
        iteration += 1;
    }

    let start_index = start - 1;
    let end_index = start_index + length;
    chars[start_index..end_index].iter().collect()
}
