use std::{str::FromStr, sync::LazyLock};

use regex::{Captures, Regex};

static RE_APPEND: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[(\d{1})\]$").unwrap());
static RE_MULTIPLY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[\*(\d{1})\]$").unwrap());
static RE_DIVIDE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[\/(\d{1})\]$").unwrap());
static RE_REPLACE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\[(\d{1})->(\d{1})\]$").unwrap());
static RE_OCT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[oct\]$").unwrap());
static RE_BKSP: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[bksp\]$").unwrap());

pub enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
}

#[derive(Debug)]
pub struct ParseButtonError;

impl FromStr for Button {
    type Err = ParseButtonError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(c) = RE_APPEND.captures(s) {
            return Ok(Button::Append(parse_num(&c, 1)?));
        }

        if let Some(c) = RE_MULTIPLY.captures(s) {
            return Ok(Button::Multiply(parse_num(&c, 1)?));
        }

        if let Some(c) = RE_DIVIDE.captures(s) {
            return Ok(Button::Divide(parse_num(&c, 1)?));
        }

        if let Some(c) = RE_REPLACE.captures(s) {
            return Ok(Button::Replace(parse_num(&c, 1)?, parse_num(&c, 2)?));
        }

        if let Some(_) = RE_OCT.captures(s) {
            return Ok(Button::Oct);
        }

        if let Some(_) = RE_BKSP.captures(s) {
            return Ok(Button::Bksp);
        }

        Err(ParseButtonError)
    }
}

impl Button {
    pub fn press(&self, current: &usize) -> usize {
        let new_val = match self {
            Button::Append(n) => current * 10 + n,
            Button::Multiply(n) => current * n,
            Button::Divide(n) => current / n,
            Button::Replace(a, b) => {
                let string = current.to_string();
                let modified = string.replace(&a.to_string(), &b.to_string());
                modified.parse().unwrap()
            }
            Button::Oct => format!("{:o}", current).parse().unwrap(),
            Button::Bksp => current / 10,
        };
        if new_val <= 9999 { new_val } else { *current }
    }
}

fn parse_num(c: &Captures<'_>, pos: usize) -> Result<usize, ParseButtonError> {
    if let Ok(num) = c[pos].parse() {
        Ok(num)
    } else {
        Err(ParseButtonError)
    }
}

#[cfg(test)]
mod test {
    use crate::day5::button::Button;

    #[test]
    fn test_from_str_append() {
        let button = "[1]".parse::<Button>().unwrap();
        assert!(matches!(button, Button::Append(n) if n == 1));
    }

    #[test]
    fn test_from_str_multiply() {
        let button = "[*2]".parse::<Button>().unwrap();
        assert!(matches!(button, Button::Multiply(n) if n == 2));
    }

    #[test]
    fn test_from_str_divide() {
        let button = "[/3]".parse::<Button>().unwrap();
        assert!(matches!(button, Button::Divide(n) if n == 3));
    }

    #[test]
    fn test_from_str_replace() {
        let button = "[4->5]".parse::<Button>().unwrap();
        assert!(matches!(button, Button::Replace(a, b) if a == 4 && b == 5));
    }

    #[test]
    fn test_from_str_oct() {
        let button = "[oct]".parse::<Button>().unwrap();
        assert!(matches!(button, Button::Oct));
    }

    #[test]
    fn test_from_str_bksp() {
        let button = "[bksp]".parse::<Button>().unwrap();
        assert!(matches!(button, Button::Bksp));
    }

    #[test]
    fn test_append_on_zero() {
        let button = Button::Append(1);
        assert_eq!(button.press(&0), 1);
    }

    #[test]
    fn test_append_on_existing() {
        let button = Button::Append(2);
        assert_eq!(button.press(&1), 12);
    }

    #[test]
    fn test_multiply_on_zero() {
        let button = Button::Multiply(11);
        assert_eq!(button.press(&0), 0);
    }

    #[test]
    fn test_multiply_on_existing() {
        let button = Button::Multiply(11);
        assert_eq!(button.press(&123), 1353);
    }

    #[test]
    fn test_divide_on_zero() {
        let button = Button::Divide(7);
        assert_eq!(button.press(&0), 0);
    }

    #[test]
    fn test_divide_on_existing() {
        let button = Button::Divide(7);
        assert_eq!(button.press(&118), 16);
    }

    #[test]
    fn test_replace() {
        let button = Button::Replace(1, 8);
        assert_eq!(button.press(&101), 808);
    }

    #[test]
    fn test_oct() {
        let button = Button::Oct;
        assert_eq!(button.press(&123), 173);
    }

    #[test]
    fn test_bksp_on_zero() {
        let button = Button::Bksp;
        assert_eq!(button.press(&0), 0);
    }

    #[test]
    fn test_bksp_on_one_digit() {
        let button = Button::Bksp;
        assert_eq!(button.press(&1), 0);
    }

    #[test]
    fn test_bksp_on_multiple_digit() {
        let button = Button::Bksp;
        assert_eq!(button.press(&12), 1);
    }
}
