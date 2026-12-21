use aoc::*;

const PATTERN: &[u8; 6] = b"roygbv";
const N: usize = PATTERN.len();

fn colour(c: u8) -> Option<usize> {
    PATTERN.iter().position(|&p| p == c)
}

fn step(cur: usize, nxt: usize) -> usize {
    match (nxt + N - cur) % N {
        0 => N,
        d => d,
    }
}

fn part1(input: &str) -> usize {
    input
        .trim()
        .bytes()
        .map(|c| colour(c).unwrap_or(0))
        .scan(0, |cur, nxt| Some(step(std::mem::replace(cur, nxt), nxt)))
        .sum()
}

fn part2(input: &str) -> usize {
    let mut byte_counts = [0usize; 256];
    for c in input.trim().bytes() {
        byte_counts[c as usize] += 1;
    }
    let mut left = PATTERN.map(|c| byte_counts[c as usize]);
    let (mut cur, mut dist) = (0, 0);
    while let Some(nxt) = (0..N)
        .filter(|&c| left[c] > 0)
        .max_by_key(|&c| step(cur, c))
    {
        dist += step(cur, nxt) + N * (left[nxt] - 1);
        left[nxt] = 0;
        cur = nxt;
    }
    dist
}

fn main() {
    let input = read_input!();
    timed("Part 1", || part1(&input));
    timed("Part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "rybryb";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 35);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 32);
    }
}
