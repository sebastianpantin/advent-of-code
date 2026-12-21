use aoc::*;

const LIMIT: usize = 1000;

fn value_counts(input: &str) -> Vec<(usize, i64)> {
    let mut counts = [0usize; LIMIT];
    let mut value = 0;
    for byte in input.trim_end().bytes().chain([b'\n']) {
        if byte == b'\n' {
            counts[value] += 1;
            value = 0;
        } else {
            value = value * 10 + (byte - b'0') as usize;
        }
    }
    counts
        .iter()
        .enumerate()
        .filter(|&(_, &count)| count > 0)
        .map(|(value, &count)| (count, value as i64))
        .collect()
}

fn part1(input: &str) -> i64 {
    value_counts(input)
        .into_iter()
        .k_largest(3)
        .map(|(_, value)| value)
        .product()
}

fn part2(input: &str) -> i64 {
    value_counts(input)
        .into_iter()
        .k_smallest(3)
        .map(|(_, value)| value)
        .product()
}

fn main() {
    let input = read_input!();
    timed("Part 1", || part1(&input));
    timed("Part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"#;

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
