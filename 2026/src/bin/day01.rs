use aoc::*;

fn value_counts(input: &str) -> HashMap<i64, usize> {
    ints(input).into_iter().counts()
}

fn by_count((value, count): &(i64, usize)) -> (usize, i64) {
    (*count, *value)
}

fn part1(input: &str) -> i64 {
    value_counts(input)
        .into_iter()
        .k_largest_by_key(3, by_count)
        .map(|(value, _)| value)
        .product()
}

fn part2(input: &str) -> i64 {
    value_counts(input)
        .into_iter()
        .k_smallest_by_key(3, by_count)
        .map(|(value, _)| value)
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
