use aoc::*;

const ILLEGIBLE_COLOR: u8 = b'?';
const ILLEGIBLE_BYTES: u64 = u64::from_ne_bytes([ILLEGIBLE_COLOR; 8]);
const LOW_SEVEN_BITS: u64 = 0x7f7f_7f7f_7f7f_7f7f;
const HIGH_BITS: u64 = 0x8080_8080_8080_8080;

fn nonzero_bytes(x: u64) -> u64 {
    (((x & LOW_SEVEN_BITS) + LOW_SEVEN_BITS) | x) & HIGH_BITS
}

fn clashes(a: u64, b: u64) -> bool {
    nonzero_bytes(a ^ b) & nonzero_bytes(a ^ ILLEGIBLE_BYTES) & nonzero_bytes(b ^ ILLEGIBLE_BYTES)
        != 0
}

const MULTIPLES: [u32; 9] = {
    let mut multiples = [0; 9];
    let mut k = 1;
    while k < 9 {
        let mut d = k;
        while d < 9 {
            multiples[k] |= 1 << d;
            d += k;
        }
        k += 1;
    }
    multiples
};

fn short_min_instructions(bar_code: &[u8]) -> usize {
    let word = bar_code
        .iter()
        .rev()
        .fold(ILLEGIBLE_BYTES, |word, &c| word << 8 | c as u64);
    let known = nonzero_bytes(word ^ ILLEGIBLE_BYTES);
    let len = bar_code.len();
    let mut clashing_distances = 0;
    for d in 1..len {
        let shift = 8 * d;
        if nonzero_bytes(word ^ word >> shift) & known & known >> shift != 0 {
            clashing_distances |= 1 << d;
        }
    }
    (1..=len)
        .find(|&k| clashing_distances & MULTIPLES[k] == 0)
        .unwrap()
}

fn neighbours_agree(padded: &[u8], len: usize, k: usize) -> bool {
    let load = |i: usize| u64::from_le_bytes(padded[i..i + 8].try_into().unwrap());
    (0..len - k)
        .step_by(8)
        .all(|i| !clashes(load(i), load(i + k)))
}

fn classes_agree(bar_code: &[u8], k: usize) -> bool {
    let mut colours = vec![ILLEGIBLE_COLOR; k];
    let mut clash = false;
    for chunk in bar_code.chunks(k) {
        for (colour, &c) in colours.iter_mut().zip(chunk) {
            let seen = if *colour == ILLEGIBLE_COLOR {
                c
            } else {
                *colour
            };
            clash |= c != ILLEGIBLE_COLOR && seen != c;
            *colour = seen;
        }
    }
    !clash
}

fn long_min_instructions(mut bar_code: Vec<u8>) -> usize {
    let len = bar_code.len();
    bar_code.extend([ILLEGIBLE_COLOR; 8]);
    (1..len)
        .find(|&k| neighbours_agree(&bar_code, len, k) && classes_agree(&bar_code[..len], k))
        .unwrap_or(len)
}

fn min_instructions(bar_code: &[u8]) -> usize {
    if bar_code.len() <= 8 {
        short_min_instructions(bar_code)
    } else {
        long_min_instructions(bar_code.to_vec())
    }
}

fn lines(input: &str) -> impl Iterator<Item = &[u8]> {
    input
        .as_bytes()
        .split(|&b| b == b'\n')
        .filter(|line| !line.is_empty())
}

fn part1(input: &str) -> usize {
    lines(input).map(min_instructions).sum()
}

fn part2(input: &str) -> usize {
    let mut bar_code = input.as_bytes().to_vec();
    bar_code.retain(|&b| b != b'\n');
    long_min_instructions(bar_code)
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
