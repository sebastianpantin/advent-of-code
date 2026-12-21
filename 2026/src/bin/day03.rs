use aoc::*;

const TREE: u8 = b'#';

struct Forest {
    trees: Vec<Pos>,
    is_tree: Vec<u64>,
    margin: i32,
    stride: i32,
}

impl Forest {
    fn parse(input: &str) -> Self {
        let rows: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
        let (height, width) = (rows.len() as i32, rows[0].len() as i32);
        let margin = width.max(height);
        let stride = width + 2 * margin;
        let cells = stride * (height + 2 * margin);
        let mut forest = Forest {
            trees: Vec::new(),
            is_tree: vec![0; cells as usize / 64 + 1],
            margin,
            stride,
        };
        for (r, row) in rows.iter().enumerate() {
            for (c, &cell) in row.iter().enumerate() {
                if cell == TREE {
                    let p = (r as i32, c as i32);
                    let i = forest.index(p);
                    forest.is_tree[i / 64] |= 1 << (i % 64);
                    forest.trees.push(p);
                }
            }
        }
        forest
    }

    fn index(&self, (r, c): Pos) -> usize {
        ((r + self.margin) * self.stride + c + self.margin) as usize
    }

    fn has_tree(&self, p: Pos) -> bool {
        let i = self.index(p);
        self.is_tree[i / 64] >> (i % 64) & 1 == 1
    }
}

fn part1(input: &str) -> usize {
    let forest = Forest::parse(input);
    let mut squares = 0;
    for (i, &(r, c)) in forest.trees.iter().enumerate() {
        let same_row = forest.trees[i + 1..].iter().take_while(|&&(r2, _)| r2 == r);
        for &(_, right) in same_row {
            let d = right - c;
            if forest.has_tree((r + d, c)) && forest.has_tree((r + d, right)) {
                squares += 1;
            }
        }
    }
    squares
}

fn part2(input: &str) -> usize {
    let forest = Forest::parse(input);
    let mut squares = 0;
    for (i, &a) in forest.trees.iter().enumerate() {
        let reachable = forest.trees[i + 1..]
            .iter()
            .take_while(|&&(r, _)| r - a.0 <= a.1);
        for &b in reachable {
            if b.1 <= a.1 {
                continue;
            }
            let turned = turn_right((b.0 - a.0, b.1 - a.1));
            if forest.has_tree(add(b, turned)) && forest.has_tree(add(a, turned)) {
                squares += 1;
            }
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
