use aoc::*;
use std::collections::HashSet;

enum Button {
    Append(String),
    Mul(u64),
    Div(u64),
    Replace(String, String),
    Oct,
    Bksp,
}

impl Button {
    fn press(&self, v: u64) -> u64 {
        match self {
            Button::Append(a) => {
                if v == 0 {
                    a.parse().unwrap()
                } else {
                    format!("{v}{a}").parse().unwrap()
                }
            }
            Button::Mul(a) => v * a,
            Button::Div(a) => v / a,
            Button::Replace(a, b) => v.to_string().replace(a.as_str(), b).parse().unwrap(),
            Button::Oct => format!("{v:o}").parse().unwrap(),
            Button::Bksp => v / 10,
        }
    }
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
            } else if let Some((a, c)) = b.split_once("->") {
                Button::Replace(a.to_string(), c.to_string())
            } else {
                Button::Append(b.to_string())
            }
        })
        .collect()
}

fn reachable(buttons: &[Button], max_presses: usize, max_value: u64) -> HashSet<u64> {
    let mut seen = HashSet::from([0]);
    let mut frontier = vec![0];
    for _ in 0..max_presses {
        if frontier.is_empty() {
            break;
        }
        let mut next = Vec::new();
        for &v in &frontier {
            for b in buttons {
                let w = b.press(v);
                let w = if w > max_value { v } else { w };
                if seen.insert(w) {
                    next.push(w);
                }
            }
        }
        frontier = next;
    }
    seen
}

fn part1(input: &str) -> u64 {
    reachable(&parse(input), 3, u64::MAX).iter().sum()
}

fn part2(input: &str) -> u64 {
    reachable(&parse(input), usize::MAX, 9999).iter().sum()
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
