use std::{
    collections::HashMap,
    fs::read_to_string,
    ops::{Add, Mul, Sub},
};

#[derive(Debug, Clone)]
struct Expr {
    constant: (f64, f64),
    terms: HashMap<String, f64>,
}

impl Expr {
    fn number(num: (f64, f64)) -> Self {
        Expr {
            constant: num,
            terms: HashMap::new(),
        }
    }

    fn var(name: &str) -> Self {
        Expr {
            constant: (0.0, 0.0),
            terms: HashMap::from([(name.to_owned(), 1.0)]),
        }
    }

    fn substitute(&self, name: &str, value: &Expr) -> Self {
        let mut result = self.clone();
        match result.terms.remove(name) {
            Some(factor) => result + value.clone() * factor,
            None => result,
        }
    }
}

impl Add for Expr {
    type Output = Expr;

    fn add(mut self, other: Self) -> Self::Output {
        self.constant.0 += other.constant.0;
        self.constant.1 += other.constant.1;
        for (name, factor) in other.terms {
            *self.terms.entry(name).or_insert(0.0) += factor;
        }
        self.terms.retain(|_, f| f.abs() > 1e-9);
        self
    }
}

impl Sub for Expr {
    type Output = Expr;

    fn sub(self, other: Self) -> Self::Output {
        self + -1.0 * other
    }
}

impl Mul<f64> for Expr {
    type Output = Expr;

    fn mul(mut self, other: f64) -> Self::Output {
        self.constant.0 *= other;
        self.constant.1 *= other;
        for (_, factor) in self.terms.iter_mut() {
            *factor *= other;
        }
        self
    }
}

impl Mul<Expr> for f64 {
    type Output = Expr;

    fn mul(self, other: Expr) -> Self::Output {
        other * self
    }
}

pub fn run(disabled: bool) {
    if disabled {
        return;
    }

    let input = read_to_string("res/day7.txt").unwrap();
    let mut expressions: Vec<Expr> = input.lines().map(|l| parse_line(l)).collect();
    let mut solutions: Vec<(String, Expr)> = Vec::new();

    while !expressions.is_empty() {
        let idx = (0..expressions.len())
            .min_by_key(|&i| expressions[i].terms.len())
            .unwrap();
        let expr = expressions.swap_remove(idx);
        if expr.terms.is_empty() {
            continue;
        }
        let (name, factor) = expr
            .terms
            .iter()
            .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
            .map(|(n, f)| (n.clone(), *f))
            .unwrap();
        let mut rest = expr;
        rest.terms.remove(&name);
        let value = rest * (-1.0 / factor);
        for e in expressions.iter_mut() {
            *e = e.substitute(&name, &value);
        }
        for (_, s) in solutions.iter_mut() {
            *s = s.substitute(&name, &value);
        }
        solutions.push((name, value))
    }

    let map: HashMap<String, Expr> = solutions.into_iter().collect();
    let x_wert = map
        .get("X")
        .filter(|e| e.terms.is_empty())
        .map(|e| e.constant);
    dbg!(x_wert);
}

fn parse_line(s: &str) -> Expr {
    let (id, rest) = s.split_once(" is ").unwrap();

    if let Some(coords) = rest.strip_prefix("at ") {
        let (x, y) = coords.split_once(",").unwrap();
        return Expr::var(id) - Expr::number((x.parse().unwrap(), y.parse().unwrap()));
    }

    if let Some((coords, other)) = rest.split_once(" from ") {
        let (x, y) = coords.split_once(",").unwrap();
        return Expr::var(other) + Expr::number((x.parse().unwrap(), y.parse().unwrap()))
            - Expr::var(id);
    }

    if let Some(others) = rest.strip_prefix("between ") {
        let (a, b) = others.split_once(" and ").unwrap();
        return 2.0 * Expr::var(id) - Expr::var(a) - Expr::var(b);
    }

    panic!("invalid line: {s}")
}
