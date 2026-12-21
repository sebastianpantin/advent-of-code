use aoc::*;
use std::ops::{Add, Div, Mul, Sub};

fn greatest_common_divisor(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.unsigned_abs(), b.unsigned_abs());
    if a == 0 || b == 0 {
        return (a | b) as i64;
    }
    let common_twos = (a | b).trailing_zeros();
    a >>= a.trailing_zeros();
    loop {
        b >>= b.trailing_zeros();
        if a > b {
            std::mem::swap(&mut a, &mut b);
        }
        b -= a;
        if b == 0 {
            return (a << common_twos) as i64;
        }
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
        if bottom == 1 {
            return Fraction { top, bottom };
        }
        let divisor = greatest_common_divisor(top, bottom) * bottom.signum();
        if divisor > 0 && divisor.count_ones() == 1 {
            let shift = divisor.trailing_zeros();
            return Fraction {
                top: top >> shift,
                bottom: bottom >> shift,
            };
        }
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
struct Equation {
    terms: Vec<(usize, Fraction)>,
    x: Fraction,
    y: Fraction,
}

impl Equation {
    fn new(terms: &[(usize, i64)], (x, y): (i64, i64)) -> Self {
        let mut equation = Equation {
            terms: Vec::with_capacity(terms.len()),
            x: Fraction::whole(x),
            y: Fraction::whole(y),
        };
        for &(name, weight) in terms {
            equation.add_term(name, Fraction::whole(weight));
        }
        equation
    }

    fn add_term(&mut self, name: usize, weight: Fraction) {
        match self.terms.iter().position(|&(n, _)| n == name) {
            Some(i) => {
                let total = self.terms[i].1 + weight;
                if total.is_zero() {
                    self.terms.swap_remove(i);
                } else {
                    self.terms[i].1 = total;
                }
            }
            None => self.terms.push((name, weight)),
        }
    }

    fn subtract(&mut self, factor: Fraction, other: &Equation) {
        for &(name, weight) in &other.terms {
            self.add_term(name, (factor * weight).negate());
        }
        self.x = self.x - factor * other.x;
        self.y = self.y - factor * other.y;
    }

    fn scale_to_one(&mut self, name: usize) {
        let weight = self.terms.iter().find(|&&(n, _)| n == name).unwrap().1;
        for (_, w) in &mut self.terms {
            *w = *w / weight;
        }
        self.x = self.x / weight;
        self.y = self.y / weight;
    }
}

struct System<'a> {
    ids: FxHashMap<&'a str, usize>,
    equations: Vec<Equation>,
}

impl<'a> System<'a> {
    fn id(&mut self, name: &'a str) -> usize {
        let next = self.ids.len();
        *self.ids.entry(name).or_insert(next)
    }
}

fn point(text: &str) -> (i64, i64) {
    let (x, y) = text.split_once(',').unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}

fn parse(input: &str) -> System<'_> {
    let lines = input.lines().count();
    let mut system = System {
        ids: FxHashMap::with_capacity_and_hasher(2 * lines, Default::default()),
        equations: Vec::with_capacity(lines),
    };
    for line in input.lines() {
        let mut words = line.split(' ');
        let mut word = || words.next().unwrap();
        let name = word();
        word();
        let kind = word();
        let equation = match kind {
            "at" => Equation::new(&[(system.id(name), 1)], point(word())),
            "between" => {
                let (a, _, b) = (word(), word(), word());
                let ids = [system.id(name), system.id(a), system.id(b)];
                Equation::new(&[(ids[0], 2), (ids[1], -1), (ids[2], -1)], (0, 0))
            }
            offset => {
                let (_, base) = (word(), word());
                let ids = [system.id(name), system.id(base)];
                Equation::new(&[(ids[0], 1), (ids[1], -1)], point(offset))
            }
        };
        system.equations.push(equation);
    }
    system
}

fn eliminate_solved(equation: &mut Equation, solved: &[Option<Equation>], keep: usize) {
    while let Some(&(name, weight)) = equation
        .terms
        .iter()
        .find(|&&(n, _)| n != keep && solved[n].is_some())
    {
        equation.subtract(weight, solved[name].as_ref().unwrap());
    }
}

fn solve(equations: Vec<Equation>, names: usize) -> Vec<Option<Equation>> {
    let mut solved = vec![None; names];
    for mut equation in equations {
        eliminate_solved(&mut equation, &solved, usize::MAX);
        let Some(&(name, _)) = equation.terms.first() else {
            assert!(equation.x.is_zero() && equation.y.is_zero());
            continue;
        };
        equation.scale_to_one(name);
        solved[name] = Some(equation);
    }
    solved
}

fn location(input: &str, name: &str) -> String {
    let system = parse(input);
    let id = system.ids[name];
    let solved = solve(system.equations, system.ids.len());
    let mut equation = solved[id].clone().unwrap();
    eliminate_solved(&mut equation, &solved, id);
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
