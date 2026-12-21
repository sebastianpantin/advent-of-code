use aoc::*;

const ILLEGIBLE_COLOR: u8 = b'?';

fn fits(bar_code: &str, k: usize) -> bool {
    let bytes = bar_code.as_bytes();

    for (&a, &b) in bytes.iter().zip(&bytes[k..]) {
        if a != b && a != ILLEGIBLE_COLOR && b != ILLEGIBLE_COLOR {
            return false;
        }
    }

    for r in 0..k {
        let mut known = bytes[r..]
            .iter()
            .step_by(k)
            .filter(|&&c| c != ILLEGIBLE_COLOR);
        if !known.all_equal() {
            return false;
        }
    }
    true
}

fn min_instructions(bar_code: &str) -> i64 {
    for k in 1..=bar_code.len() {
        if fits(bar_code, k) {
            return k as i64;
        }
    }
    0
}

fn part1(input: &str) -> i64 {
    input.trim().lines().map(min_instructions).sum()
}

fn part2(input: &str) -> i64 {
    let bar_code: String = input.lines().collect();

    min_instructions(&bar_code)
}

fn main() {
    let input = read_input!();
    timed("Part 1", || part1(&input));
    timed("Part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
"#;

    const EXAMPLE_2: &str = r#"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"#;

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 16);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE_2), 16);
    }
}
