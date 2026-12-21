use aoc::*;

const TREE: u8 = b'#';

type Bits = [u8; 48];

const WINDOW: i32 = 56;

struct Forest {
    trees: Vec<Pos>,
    rows: Vec<Bits>,
    columns: Vec<Bits>,
    diagonals: Vec<Bits>,
    height: i32,
    width: i32,
}

fn set(bits: &mut Bits, i: i32) {
    bits[i as usize / 8] |= 1 << (i % 8);
}

fn window(bits: &Bits, start: i32) -> u64 {
    let byte = start as usize / 8;
    let word = u64::from_le_bytes(bits[byte..byte + 8].try_into().unwrap());
    (word >> (start % 8)) & ((1 << WINDOW) - 1)
}

impl Forest {
    fn parse(input: &str) -> Self {
        let lines: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
        let (height, width) = (lines.len() as i32, lines[0].len() as i32);
        let mut forest = Forest {
            trees: Vec::new(),
            rows: vec![[0; 48]; height as usize],
            columns: vec![[0; 48]; width as usize],
            diagonals: vec![[0; 48]; (height + width) as usize],
            height,
            width,
        };
        for (r, line) in lines.iter().enumerate() {
            for (c, &cell) in line.iter().enumerate() {
                if cell == TREE {
                    let (r, c) = (r as i32, c as i32);
                    set(&mut forest.rows[r as usize], c);
                    set(&mut forest.columns[c as usize], r);
                    let diagonal = forest.diagonal(r, c);
                    set(&mut forest.diagonals[diagonal], r);
                    forest.trees.push((r, c));
                }
            }
        }
        forest
    }

    fn diagonal(&self, r: i32, c: i32) -> usize {
        (c - r + self.height) as usize
    }

    fn count_sizes(&self, right: Pos, down: Pos, across: Pos, sizes: i32) -> u32 {
        let row = &self.rows[right.0 as usize];
        let column = &self.columns[down.1 as usize];
        let diagonal = &self.diagonals[self.diagonal(across.0, across.1)];
        (0..sizes)
            .step_by(WINDOW as usize)
            .map(|step| {
                let found = window(row, right.1 + step)
                    & window(column, down.0 + step)
                    & window(diagonal, across.0 + step);
                found.count_ones()
            })
            .sum()
    }
}

fn part1(input: &str) -> u32 {
    let forest = Forest::parse(input);
    forest
        .trees
        .iter()
        .map(|&(r, c)| {
            let sizes = (forest.width - 1 - c).min(forest.height - 1 - r);
            forest.count_sizes((r, c + 1), (r + 1, c), (r + 1, c + 1), sizes)
        })
        .sum()
}

fn part2(input: &str) -> u32 {
    let forest = Forest::parse(input);
    let mut squares = 0;
    for &(r, c) in &forest.trees {
        for down in 0..=c.min(forest.height - 1 - r) {
            let row = r + down;
            let sizes = (forest.width - 1 - c).min(forest.height - 1 - row);
            squares += forest.count_sizes(
                (row, c + 1),
                (r + 1, c - down),
                (row + 1, c - down + 1),
                sizes,
            );
        }
    }
    squares
}

fn main() {
    let input = read_input!();
    timed("Part 1", || part1(&input));
    timed("Part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
"#;

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 0);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 6);
    }
}
