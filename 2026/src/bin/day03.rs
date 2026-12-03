use aoc::*;

const TREE: u8 = b'#';

fn find_squares(r: i32, c: i32, grid: &Grid) -> i32 {
    let mut squares = 0;
    for d in 1..(grid.width - c).min(grid.height - r) {
        if grid.get((r, c + d)) == Some(TREE)
            && grid.get((r + d, c)) == Some(TREE)
            && grid.get((r + d, c + d)) == Some(TREE)
        {
            squares += 1;
        }
    }

    squares
}

fn part1(input: &str) -> i32 {
    let grid = Grid::parse(input);
    let mut squares = 0;
    for (r, c) in grid.positions() {
        let char = grid[(r, c)];
        if char == TREE {
            squares += find_squares(r, c, &grid);
        }
    }
    squares
}

fn part2(input: &str) -> i32 {
    let grid = Grid::parse(input);
    let mut all_tree_pos: Vec<Pos> = Vec::new();
    let mut squares = 0;
    for (r, c) in grid.positions() {
        let char = grid[(r, c)];
        if char == TREE {
            all_tree_pos.push((r, c));
        }
    }
    for (i, &a) in all_tree_pos.iter().enumerate() {
        for &b in &all_tree_pos[i + 1..] {
            if b.1 <= a.1 {
                continue;
            }
            let step = (b.0 - a.0, b.1 - a.1);
            let turned = turn_right(step);
            let c = add(b, turned);
            let d = add(a, turned);

            if grid.get(c) == Some(TREE) && grid.get(d) == Some(TREE) {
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
