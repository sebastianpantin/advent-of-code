use aoc::*;

struct Puzzle {
    seed: Vec<u8>,
    start: u64,
    length: u64,
}

fn parse(input: &str) -> Puzzle {
    let value = |label: &str| {
        input
            .lines()
            .find_map(|line| line.strip_prefix(label))
            .unwrap()
            .trim()
    };
    Puzzle {
        seed: value("Seed:").as_bytes().to_vec(),
        start: value("Password start:").parse().unwrap(),
        length: value("Password length:").parse().unwrap(),
    }
}

fn length_after(seed_length: u64, step: u64) -> u64 {
    seed_length + step * (step + 1) / 2
}

fn step_that_added(seed_length: u64, index: u64) -> u64 {
    let mut step = (2 * (index - seed_length)).isqrt().max(1);
    while length_after(seed_length, step) <= index {
        step += 1;
    }
    while step > 1 && length_after(seed_length, step - 1) > index {
        step -= 1;
    }
    step
}

fn letter_at(seed: &[u8], mut index: u64) -> u8 {
    let seed_length = seed.len() as u64;
    while index >= seed_length {
        let step = step_that_added(seed_length, index);
        let offset = index - length_after(seed_length, step - 1);
        index = 2 * step - 2 - offset;
    }
    seed[index as usize]
}

fn password(puzzle: &Puzzle, start: u64) -> String {
    (start - 1..start - 1 + puzzle.length)
        .map(|index| letter_at(&puzzle.seed, index) as char)
        .collect()
}

fn part1(input: &str) -> String {
    let puzzle = parse(input);
    password(&puzzle, puzzle.start)
}

fn part2(input: &str) -> String {
    let puzzle = parse(input);
    password(&puzzle, puzzle.start + 100_000_000_000_000)
}

fn main() {
    let input = read_input!();
    timed("Part 1", || part1(&input));
    timed("Part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"Seed: abcde
Password start: 60
Password length: 8
"#;

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "dceacbed");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "edebcaac");
    }
}
