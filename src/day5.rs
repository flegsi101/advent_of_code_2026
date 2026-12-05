use std::{collections::HashSet, sync::LazyLock};

use regex::Regex;

static RE_APPEND: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[(\d{1})\]$").unwrap());
static RE_MULTIPLY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[\*(\d{1})\]$").unwrap());
static RE_DIVIDE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[\/(\d{1})\]$").unwrap());
static RE_REPLACE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\[(\d{1})->(\d{1})\]$").unwrap());
static RE_OCT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[oct\]$").unwrap());
static RE_BKSP: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[bksp\]$").unwrap());

#[derive(Debug, Clone)]
enum Button {
    Append(String, usize),
    Multiply(String, usize),
    Divide(String, usize),
    Replace(String, usize, usize),
    Oct(String),
    Bksp(String),
}

impl Button {
    fn press(&self, current: &str) -> String {
        match self {
            Button::Append(_, n) => append(current, n),
            Button::Multiply(_, n) => multiply(current, n),
            Button::Divide(_, n) => divide(current, n),
            Button::Replace(_, a, b) => replace(current, a, b),
            Button::Oct(_) => oct(current),
            Button::Bksp(_) => bksp(current),
        }
    }

    fn name(&self) -> &str {
        match self {
            Button::Append(text, _)
            | Button::Multiply(text, _)
            | Button::Divide(text, _)
            | Button::Replace(text, _, _)
            | Button::Oct(text)
            | Button::Bksp(text) => &text,
        }
    }
}

pub fn run(disabled: bool) {
    if disabled {
        return;
    }

    println!("--- Day 5: Rhythmic Factory ---");

    let buttons: Vec<Button> = "[6] [*8] [9] [oct] [bksp] [*9] [/3] [0->5] [1->9]"
        .split(" ")
        .map(|text| parse_button(text).unwrap())
        .collect();

    let mut sums = HashSet::new();

    for i in 0..buttons.len() {
        sums.insert(press_sequence(&[&buttons[i]]));
        for j in 0..buttons.len() {
            sums.insert(press_sequence(&[&buttons[i], &buttons[j]]));
            for k in 0..buttons.len() {
                sums.insert(press_sequence(&[&buttons[i], &buttons[j], &buttons[k]]));
            }
        }
    }

    let mut list: Vec<usize> = sums.into_iter().collect();
    list.sort();
    //println!("{:?}", list);
    println!("{}", list.iter().sum::<usize>())
}

fn parse_button(text: &str) -> Option<Button> {
    if let Some(c) = RE_APPEND.captures(text) {
        return Some(Button::Append(text.to_string(), c[1].parse().ok()?));
    }
    if let Some(c) = RE_MULTIPLY.captures(text) {
        return Some(Button::Multiply(text.to_string(), c[1].parse().ok()?));
    }
    if let Some(c) = RE_DIVIDE.captures(text) {
        return Some(Button::Divide(text.to_string(), c[1].parse().ok()?));
    }
    if let Some(c) = RE_REPLACE.captures(text) {
        return Some(Button::Replace(
            text.to_string(),
            c[1].parse().ok()?,
            c[2].parse().ok()?,
        ));
    }
    if let Some(_) = RE_OCT.captures(text) {
        return Some(Button::Oct(text.to_string()));
    }
    if let Some(_) = RE_BKSP.captures(text) {
        return Some(Button::Bksp(text.to_string()));
    }
    None
}

fn press_sequence(buttons: &[&Button]) -> usize {
    let mut value = String::from("0");

    for button in buttons {
        value = button.press(&value);
    }

    let seq = buttons
        .iter()
        .map(|b| b.name())
        .collect::<Vec<_>>()
        .join(" ");
    //println!("{:6}: {}", value, seq);

    return value.parse().unwrap();
}

fn append(current: &str, num: &usize) -> String {
    if current == "0" {
        num.to_string()
    } else {
        format!("{}{}", current, num)
    }
}

fn multiply(current: &str, num: &usize) -> String {
    let numeric: usize = current.parse().unwrap();
    (numeric * num).to_string()
}

fn divide(current: &str, num: &usize) -> String {
    let numeric: usize = current.parse().unwrap();
    (numeric / num).to_string()
}

fn replace(current: &str, a: &usize, b: &usize) -> String {
    current.replace(&a.to_string(), &b.to_string())
}

fn oct(current: &str) -> String {
    let numeric: usize = current.parse().unwrap();
    format!("{:o}", numeric)
}

fn bksp(current: &str) -> String {
    if current.len() == 1 {
        String::from("0")
    } else {
        current[0..current.len() - 1].to_string()
    }
}

#[cfg(test)]
mod tets {
    use crate::day5::{Button, append, bksp, divide, multiply, oct, parse_button, replace};

    #[test]
    fn test_append_on_zero() {
        assert_eq!(append("0", &3), "3");
    }

    #[test]
    fn test_append_on_existing() {
        assert_eq!(append("3", &3), "33");
    }

    #[test]
    fn test_multiply_on_zero() {
        assert_eq!(multiply("0", &11), "0");
    }

    #[test]
    fn test_multiply_on_existing() {
        assert_eq!(multiply("123", &11), "1353");
    }

    #[test]
    fn test_divide_on_zero() {
        assert_eq!(divide("0", &7), "0");
    }

    #[test]
    fn test_divide_on_existing() {
        assert_eq!(divide("118", &7), "16");
    }

    #[test]
    fn test_replace() {
        assert_eq!(replace("101", &1, &8), "808")
    }

    #[test]
    fn test_oct() {
        assert_eq!(oct("123"), "173");
    }

    #[test]
    fn test_bksp_on_zero() {
        assert_eq!(bksp("0"), "0");
    }

    #[test]
    fn test_bksp_on_one_digit() {
        assert_eq!(bksp("1"), "0");
    }

    #[test]
    fn test_bksp_on_multiple_digit() {
        assert_eq!(bksp("12"), "1");
    }

    #[test]
    fn test_parse_button_append() {
        let button = parse_button("[1]");
        assert!(button.is_some(), "button should not be none");
        assert!(matches!(button.unwrap(), Button::Append(_, n) if n == 1));
    }

    #[test]
    fn test_parse_button_multiply() {
        let button = parse_button("[*2]");
        assert!(button.is_some(), "button should not be none");
        assert!(matches!(button.unwrap(), Button::Multiply(_, n) if n == 2));
    }

    #[test]
    fn test_parse_button_divide() {
        let button = parse_button("[/3]");
        assert!(button.is_some(), "button should not be none");
        assert!(matches!(button.unwrap(), Button::Divide(_, n) if n == 3));
    }

    #[test]
    fn test_parse_button_replace() {
        let button = parse_button("[4->5]");
        assert!(button.is_some(), "button should not be none");
        assert!(matches!(button.unwrap(), Button::Replace(_, a, b) if a == 4 && b == 5));
    }

    #[test]
    fn test_parse_button_oct() {
        let button = parse_button("[oct]");
        assert!(button.is_some(), "button should not be none");
        assert!(matches!(button.unwrap(), Button::Oct(_)));
    }

    #[test]
    fn test_parse_button_bksp() {
        let button = parse_button("[bksp]");
        assert!(button.is_some(), "button should not be none");
        assert!(matches!(button.unwrap(), Button::Bksp(_)));
    }
}
