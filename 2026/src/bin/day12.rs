use aoc::*;

const OPEN: u8 = b'.';
const OUTERMOST_ROOM: u8 = b'T';
const RECURSIVE_EXPANSIONS: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

use Side::*;

const SIDES: [Side; 4] = [Left, Right, Top, Bottom];

impl Side {
    fn step(self) -> Pos {
        match self {
            Left => (0, -1),
            Right => (0, 1),
            Top => (-1, 0),
            Bottom => (1, 0),
        }
    }

    fn opposite(self) -> Side {
        match self {
            Left => Right,
            Right => Left,
            Top => Bottom,
            Bottom => Top,
        }
    }

    fn middle_of(self, size: i32) -> Pos {
        let middle = size / 2;
        match self {
            Left => (middle, 0),
            Right => (middle, size - 1),
            Top => (0, middle),
            Bottom => (size - 1, middle),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Point {
    LeftEdge,
    Door(Side),
    RightEdge,
}

use Point::*;

const STARTS: [Point; 5] = [LeftEdge, Door(Left), Door(Right), Door(Top), Door(Bottom)];
const ENDS: [Point; 5] = [Door(Left), Door(Right), Door(Top), Door(Bottom), RightEdge];

type Summary = FxHashMap<(Point, Point), u64>;

struct Room {
    recursive: Grid,
    mundane: Grid,
}

fn parse(input: &str) -> FxHashMap<u8, Room> {
    input
        .split("Room \"")
        .skip(1)
        .map(|chunk| {
            let mut blocks = chunk.split("\n\n").map(str::trim).filter(|b| !b.is_empty());
            let name = blocks.next().unwrap().as_bytes()[0];
            let recursive = Grid::parse(blocks.next().unwrap());
            let mundane = Grid::parse(blocks.next().unwrap());
            (name, Room { recursive, mundane })
        })
        .collect()
}

fn mundane_summary(maze: &Grid) -> Summary {
    let position = |point| match point {
        LeftEdge => Left.middle_of(maze.height),
        RightEdge => Right.middle_of(maze.height),
        Door(side) => side.middle_of(maze.height),
    };
    let mut summary = Summary::default();
    for start in STARTS {
        let distances = bfs(position(start), |&p| {
            maze.neighbours(p, &DIRS4)
                .filter(|&n| maze[n] == OPEN)
                .collect::<Vec<_>>()
        });
        for end in ENDS {
            if let Some(&steps) = distances.get(&position(end)) {
                summary.insert((start, end), steps as u64);
            }
        }
    }
    summary
}

#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Node {
    LeftEdge,
    Door(Pos, Side),
    RightEdge,
}

fn recursive_summary(template: &Grid, rooms_inside: &FxHashMap<u8, Summary>) -> Summary {
    let size = template.height;
    let cost =
        |cell: Pos, from: Point, to: Point| rooms_inside[&template[cell]].get(&(from, to)).copied();
    let next = |node: &Node| {
        let mut moves = vec![];
        match *node {
            Node::LeftEdge => {
                for row in 0..size {
                    for side in SIDES {
                        if let Some(steps) = cost((row, 0), LeftEdge, Door(side)) {
                            moves.push((Node::Door((row, 0), side), steps));
                        }
                    }
                }
            }
            Node::Door(cell, side) => {
                for other in SIDES.into_iter().filter(|&other| other != side) {
                    if let Some(steps) = cost(cell, Door(side), Door(other)) {
                        moves.push((Node::Door(cell, other), steps));
                    }
                }
                if cell.1 == size - 1
                    && let Some(steps) = cost(cell, Door(side), RightEdge)
                {
                    moves.push((Node::RightEdge, steps));
                }
                let neighbour = add(cell, side.step());
                if template.contains(neighbour) {
                    moves.push((Node::Door(neighbour, side.opposite()), 1));
                }
            }
            Node::RightEdge => {}
        }
        moves
    };
    let node = |point| match point {
        LeftEdge => Node::LeftEdge,
        RightEdge => Node::RightEdge,
        Door(side) => Node::Door(side.middle_of(size), side),
    };
    let mut summary = Summary::default();
    for start in STARTS {
        let distances = dijkstra_all(node(start), next);
        for end in ENDS {
            if let Some(&steps) = distances.get(&node(end)) {
                summary.insert((start, end), steps);
            }
        }
    }
    summary
}

fn part1(input: &str) -> u64 {
    let rooms = parse(input);
    let mut summaries: FxHashMap<u8, Summary> = rooms
        .iter()
        .map(|(&name, room)| (name, mundane_summary(&room.mundane)))
        .collect();
    for _ in 0..=RECURSIVE_EXPANSIONS {
        summaries = rooms
            .iter()
            .map(|(&name, room)| (name, recursive_summary(&room.recursive, &summaries)))
            .collect();
    }
    summaries[&OUTERMOST_ROOM][&(LeftEdge, RightEdge)]
}

fn main() {
    let input = read_input!();
    timed("Part 1", || part1(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
"#;

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 19472200);
    }
}
