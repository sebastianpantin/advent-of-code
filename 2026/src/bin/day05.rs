use aoc::*;

enum Button {
    Append { value: u64, scale: u64 },
    Mul(u64),
    Div(u64),
    Replace { from: u64, to: u64 },
    Oct,
    Bksp,
}

fn map_digits(v: u64, base: u64, digit: impl Fn(u64) -> u64) -> u64 {
    if v == 0 {
        return digit(0);
    }
    let (mut rest, mut out, mut place) = (v, 0, 1);
    while rest > 0 {
        out += place * digit(rest % base);
        place *= 10;
        rest /= base;
    }
    out
}

impl Button {
    fn press(&self, v: u64) -> u64 {
        match *self {
            Button::Append { value, scale } => {
                if v == 0 {
                    value
                } else {
                    v * scale + value
                }
            }
            Button::Mul(a) => v * a,
            Button::Div(a) => v / a,
            Button::Replace { from, to } => map_digits(v, 10, |d| if d == from { to } else { d }),
            Button::Oct => map_digits(v, 8, |d| d),
            Button::Bksp => v / 10,
        }
    }
}

fn digit(text: &str) -> u64 {
    assert_eq!(text.len(), 1);
    text.parse().unwrap()
}

fn parse(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|b| {
            let b = b.trim_start_matches('[').trim_end_matches(']');
            if b == "oct" {
                Button::Oct
            } else if b == "bksp" {
                Button::Bksp
            } else if let Some(a) = b.strip_prefix('*') {
                Button::Mul(a.parse().unwrap())
            } else if let Some(a) = b.strip_prefix('/') {
                Button::Div(a.parse().unwrap())
            } else if let Some((from, to)) = b.split_once("->") {
                Button::Replace {
                    from: digit(from),
                    to: digit(to),
                }
            } else {
                Button::Append {
                    value: b.parse().unwrap(),
                    scale: 10u64.pow(b.len() as u32),
                }
            }
        })
        .collect()
}

fn reachable(buttons: &[Button], max_presses: usize) -> FxHashSet<u64> {
    let mut seen = FxHashSet::from_iter([0]);
    let mut frontier = vec![0];
    for _ in 0..max_presses {
        let mut next = Vec::new();
        for &v in &frontier {
            for b in buttons {
                let w = b.press(v);
                if seen.insert(w) {
                    next.push(w);
                }
            }
        }
        frontier = next;
    }
    seen
}

fn reachable_below(buttons: &[Button], limit: u64) -> Vec<u64> {
    let mut seen = vec![false; limit as usize];
    seen[0] = true;
    let mut stack = vec![0];
    while let Some(v) = stack.pop() {
        for b in buttons {
            let w = b.press(v);
            if w < limit && !seen[w as usize] {
                seen[w as usize] = true;
                stack.push(w);
            }
        }
    }
    (0..limit).filter(|&v| seen[v as usize]).collect()
}

fn part1(input: &str) -> u64 {
    reachable(&parse(input), 3).iter().sum()
}

fn part2(input: &str) -> u64 {
    reachable_below(&parse(input), 10_000).iter().sum()
}

fn main() {
    let input = read_input!();
    timed("Part 1", || part1(&input));
    timed("Part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"[9] [*9] [/2] [1->9] [oct] [bksp]
"#;

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 4268);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 35332647);
    }
}
