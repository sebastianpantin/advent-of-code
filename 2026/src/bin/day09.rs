use aoc::*;

const UP: usize = 0;
const RIGHT: usize = 1;
const DOWN: usize = 2;
const LEFT: usize = 3;

struct Shape {
    symbol: u8,
    sides: [usize; 2],
    print_time: i64,
}

const SHAPES: [Shape; 6] = [
    Shape {
        symbol: b'|',
        sides: [UP, DOWN],
        print_time: 2,
    },
    Shape {
        symbol: b'-',
        sides: [LEFT, RIGHT],
        print_time: 3,
    },
    Shape {
        symbol: b'F',
        sides: [DOWN, RIGHT],
        print_time: 5,
    },
    Shape {
        symbol: b'7',
        sides: [DOWN, LEFT],
        print_time: 7,
    },
    Shape {
        symbol: b'L',
        sides: [UP, RIGHT],
        print_time: 11,
    },
    Shape {
        symbol: b'J',
        sides: [UP, LEFT],
        print_time: 13,
    },
];

const OBSTRUCTION: u8 = b'#';
const DAMAGED: u8 = b'.';

fn opposite(side: usize) -> usize {
    (side + 2) % 4
}

fn connects(shape: usize, side: usize) -> bool {
    SHAPES[shape].sides.contains(&side)
}

#[derive(Clone, Copy, PartialEq)]
struct Shapes(u8);

impl Shapes {
    const ALL: Shapes = Shapes((1 << SHAPES.len()) - 1);

    fn only(shape: usize) -> Self {
        Shapes(1 << shape)
    }

    fn iter(self) -> impl Iterator<Item = usize> {
        (0..SHAPES.len()).filter(move |&shape| self.0 >> shape & 1 == 1)
    }

    fn count(self) -> u32 {
        self.0.count_ones()
    }

    fn keep(self, wanted: impl Fn(usize) -> bool) -> Self {
        Shapes(
            self.iter()
                .filter(|&shape| wanted(shape))
                .fold(0, |bits, shape| bits | 1 << shape),
        )
    }

    fn some_connect(self, side: usize) -> bool {
        self.iter().any(|shape| connects(shape, side))
    }

    fn all_connect(self, side: usize) -> bool {
        self.count() > 0 && self.iter().all(|shape| connects(shape, side))
    }
}

#[derive(Clone)]
struct Board {
    grid: Grid,
    shapes: Vec<Shapes>,
    traces: Vec<Pos>,
}

impl Board {
    fn parse(input: &str) -> Self {
        let grid = Grid::parse(input);
        let shapes = grid
            .cells
            .iter()
            .map(|&cell| match cell {
                OBSTRUCTION => Shapes(0),
                DAMAGED => Shapes::ALL,
                symbol => Shapes::only(SHAPES.iter().position(|s| s.symbol == symbol).unwrap()),
            })
            .collect();
        let traces = grid
            .positions()
            .filter(|&p| grid[p] != OBSTRUCTION)
            .collect();
        Board {
            grid,
            shapes,
            traces,
        }
    }

    fn index(&self, (r, c): Pos) -> usize {
        (r * self.grid.width + c) as usize
    }

    fn trace_at(&self, p: Pos) -> Option<Shapes> {
        (self.grid.contains(p) && self.grid[p] != OBSTRUCTION).then(|| self.shapes[self.index(p)])
    }

    fn connected(&self, tile: Pos, side: usize) -> bool {
        let neighbour = add(tile, DIRS4[side]);
        self.trace_at(tile).is_some_and(|s| s.all_connect(side))
            && self
                .trace_at(neighbour)
                .is_some_and(|s| s.all_connect(opposite(side)))
    }

    fn fits(&self, tile: Pos, shape: usize) -> bool {
        (0..4).all(|side| {
            let wanted = connects(shape, side);
            match self.trace_at(add(tile, DIRS4[side])) {
                None => !wanted,
                Some(neighbour) if wanted => neighbour.some_connect(opposite(side)),
                Some(neighbour) => !neighbour.all_connect(opposite(side)),
            }
        })
    }

    fn propagate(&mut self, mut queue: Vec<Pos>) -> bool {
        while let Some(tile) = queue.pop() {
            let i = self.index(tile);
            let fitting = self.shapes[i].keep(|shape| self.fits(tile, shape));
            if fitting.count() == 0 {
                return false;
            }
            if fitting != self.shapes[i] {
                self.shapes[i] = fitting;
                queue.extend(
                    DIRS4
                        .iter()
                        .map(|&d| add(tile, d))
                        .filter(|&n| self.trace_at(n).is_some()),
                );
            }
        }
        true
    }

    fn deduce(&mut self) -> bool {
        self.propagate(self.traces.clone())
    }

    fn circuits(&self) -> (Vec<usize>, Vec<usize>) {
        let mut circuit = vec![usize::MAX; self.shapes.len()];
        let mut sizes = Vec::new();
        for &start in &self.traces {
            if circuit[self.index(start)] != usize::MAX {
                continue;
            }
            let id = sizes.len();
            let mut size = 0;
            let mut stack = vec![start];
            circuit[self.index(start)] = id;
            while let Some(tile) = stack.pop() {
                size += 1;
                for side in (0..4).filter(|&side| self.connected(tile, side)) {
                    let next = add(tile, DIRS4[side]);
                    if circuit[self.index(next)] == usize::MAX {
                        circuit[self.index(next)] = id;
                        stack.push(next);
                    }
                }
            }
            sizes.push(size);
        }
        (circuit, sizes)
    }

    fn forbid_small_loops(&mut self) -> Vec<Pos> {
        let (circuit, sizes) = self.circuits();
        let mut changed = Vec::new();
        for &tile in &self.traces {
            let i = self.index(tile);
            let closes_small_loop = |shape: usize| {
                SHAPES[shape].sides.iter().any(|&side| {
                    let neighbour = add(tile, DIRS4[side]);
                    !self.connected(tile, side)
                        && circuit[i] == circuit[self.index(neighbour)]
                        && sizes[circuit[i]] < self.traces.len()
                })
            };
            let allowed = self.shapes[i].keep(|shape| !closes_small_loop(shape));
            if allowed != self.shapes[i] {
                self.shapes[i] = allowed;
                changed.push(tile);
            }
        }
        changed
    }

    fn solve(mut self) -> Option<Board> {
        if !self.deduce() {
            return None;
        }
        loop {
            let changed = self.forbid_small_loops();
            if changed.is_empty() {
                break;
            }
            if !self.propagate(changed) {
                return None;
            }
        }
        let undecided = self
            .traces
            .iter()
            .copied()
            .filter(|&p| self.shapes[self.index(p)].count() > 1)
            .min_by_key(|&p| self.shapes[self.index(p)].count());
        let Some(tile) = undecided else {
            let (_, sizes) = self.circuits();
            return (sizes.len() == 1).then_some(self);
        };
        let i = self.index(tile);
        self.shapes[i].iter().find_map(|shape| {
            let mut guess = self.clone();
            guess.shapes[i] = Shapes::only(shape);
            guess.solve()
        })
    }

    fn print_time(&self) -> i64 {
        self.traces
            .iter()
            .map(|&(r, c)| (r, c, self.shapes[self.index((r, c))]))
            .filter(|&(_, _, shapes)| shapes.count() == 1)
            .map(|(r, c, shapes)| {
                let shape = shapes.iter().next().unwrap();
                let position_factor = 1 + r as i64 + 1000 * c as i64;
                SHAPES[shape].print_time * position_factor
            })
            .sum()
    }
}

fn part1(input: &str) -> i64 {
    let mut board = Board::parse(input);
    assert!(board.deduce());
    board.print_time()
}

fn part2(input: &str) -> i64 {
    Board::parse(input)
        .solve()
        .expect("no single loop fits")
        .print_time()
}

fn main() {
    let input = read_input!();
    timed("Part 1", || part1(&input));
    timed("Part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"...#..
......
F...F.
L..7..
......
...#..
"#;

    const SMALL: &str = r#"F-7
|#|
L-J
"#;

    const LARGE: &str = r#"..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
"#;

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 290521);
    }

    #[test]
    fn part1_small() {
        assert_eq!(part1(SMALL), 50104);
    }

    #[test]
    fn part1_large() {
        assert_eq!(part1(LARGE), 1853455);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 662985);
    }

    #[test]
    fn part2_large() {
        assert_eq!(part2(LARGE), 2663193);
    }
}
