use aoc::*;
use std::ops::{Add, Div, Mul, Sub};

fn greatest_common_divisor(a: i64, b: i64) -> i64 {
    if b == 0 {
        a.abs()
    } else {
        greatest_common_divisor(b, a % b)
    }
}

fn times(a: i64, b: i64) -> i64 {
    a.checked_mul(b).expect("fraction overflow")
}

fn plus(a: i64, b: i64) -> i64 {
    a.checked_add(b).expect("fraction overflow")
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Fraction {
    top: i64,
    bottom: i64,
}

impl Fraction {
    fn new(top: i64, bottom: i64) -> Self {
        let divisor = greatest_common_divisor(top, bottom) * bottom.signum();
        Fraction {
            top: top / divisor,
            bottom: bottom / divisor,
        }
    }

    fn whole(n: i64) -> Self {
        Fraction::new(n, 1)
    }

    fn is_zero(self) -> bool {
        self.top == 0
    }

    fn to_whole(self) -> i64 {
        assert_eq!(self.bottom, 1);
        self.top
    }

    fn negate(self) -> Self {
        Fraction::new(-self.top, self.bottom)
    }
}

impl Add for Fraction {
    type Output = Fraction;
    fn add(self, other: Fraction) -> Fraction {
        Fraction::new(
            plus(times(self.top, other.bottom), times(other.top, self.bottom)),
            times(self.bottom, other.bottom),
        )
    }
}

impl Sub for Fraction {
    type Output = Fraction;
    fn sub(self, other: Fraction) -> Fraction {
        self + other.negate()
    }
}

impl Mul for Fraction {
    type Output = Fraction;
    fn mul(self, other: Fraction) -> Fraction {
        Fraction::new(times(self.top, other.top), times(self.bottom, other.bottom))
    }
}

impl Div for Fraction {
    type Output = Fraction;
    fn div(self, other: Fraction) -> Fraction {
        Fraction::new(times(self.top, other.bottom), times(self.bottom, other.top))
    }
}

#[derive(Clone)]
struct Equation<'a> {
    terms: FxHashMap<&'a str, Fraction>,
    x: Fraction,
    y: Fraction,
}

impl<'a> Equation<'a> {
    fn new(terms: &[(&'a str, i64)], (x, y): (i64, i64)) -> Self {
        let mut combined: FxHashMap<&str, Fraction> = FxHashMap::default();
        for &(name, weight) in terms {
            let total =
                combined.get(name).copied().unwrap_or(Fraction::whole(0)) + Fraction::whole(weight);
            combined.insert(name, total);
        }
        combined.retain(|_, weight| !weight.is_zero());
        Equation {
            terms: combined,
            x: Fraction::whole(x),
            y: Fraction::whole(y),
        }
    }

    fn subtract(&mut self, factor: Fraction, other: &Equation<'a>) {
        for (&name, &weight) in &other.terms {
            let current = self.terms.get(name).copied().unwrap_or(Fraction::whole(0));
            let updated = current - factor * weight;
            if updated.is_zero() {
                self.terms.remove(name);
            } else {
                self.terms.insert(name, updated);
            }
        }
        self.x = self.x - factor * other.x;
        self.y = self.y - factor * other.y;
    }

    fn scale_to_one(&mut self, name: &str) {
        let weight = self.terms[name];
        for w in self.terms.values_mut() {
            *w = *w / weight;
        }
        self.x = self.x / weight;
        self.y = self.y / weight;
    }
}

fn point(text: &str) -> (i64, i64) {
    let (x, y) = text.split_once(',').unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}

fn parse(input: &str) -> Vec<Equation<'_>> {
    input
        .lines()
        .map(|line| {
            let (name, rest) = line.split_once(" is ").unwrap();
            if let Some(at) = rest.strip_prefix("at ") {
                Equation::new(&[(name, 1)], point(at))
            } else if let Some(pair) = rest.strip_prefix("between ") {
                let (a, b) = pair.split_once(" and ").unwrap();
                Equation::new(&[(name, 2), (a, -1), (b, -1)], (0, 0))
            } else {
                let (offset, base) = rest.split_once(" from ").unwrap();
                Equation::new(&[(name, 1), (base, -1)], point(offset))
            }
        })
        .collect()
}

fn eliminate_solved<'a>(
    equation: &mut Equation<'a>,
    solved: &FxHashMap<&'a str, Equation<'a>>,
    keep: &str,
) {
    while let Some((&name, &weight)) = equation
        .terms
        .iter()
        .find(|&(&n, _)| n != keep && solved.contains_key(n))
    {
        equation.subtract(weight, &solved[name]);
    }
}

fn solve<'a>(equations: Vec<Equation<'a>>) -> FxHashMap<&'a str, Equation<'a>> {
    let mut solved: FxHashMap<&str, Equation> = FxHashMap::default();
    for mut equation in equations {
        eliminate_solved(&mut equation, &solved, "");
        let Some(&name) = equation.terms.keys().next() else {
            assert!(equation.x.is_zero() && equation.y.is_zero());
            continue;
        };
        equation.scale_to_one(name);
        solved.insert(name, equation);
    }
    solved
}

fn location(input: &str, name: &str) -> String {
    let solved = solve(parse(input));
    let mut equation = solved[name].clone();
    eliminate_solved(&mut equation, &solved, name);
    assert_eq!(equation.terms.len(), 1);
    format!("{},{}", equation.x.to_whole(), equation.y.to_whole())
}

fn part1(input: &str) -> String {
    location(input, "SHOVEL")
}

fn part2(input: &str) -> String {
    location(input, "X")
}

fn main() {
    let input = read_input!();
    timed("Part 1", || part1(&input));
    timed("Part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
"#;

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "10185,13797");
    }

    #[test]
    fn part2_example() {
        let input = format!("{EXAMPLE}SHOVEL is between X and A\n");
        assert_eq!(part2(&input), "9764,13887");
    }
}
