use aoc::*;

const CRYSTAL: u8 = b'#';
const ROBOT: u8 = b'@';
const SHELTER: u8 = b'S';

fn steps_to_own_shelter(region: &Grid, robot: Pos) -> usize {
    let distances = bfs(robot, |&p| {
        region
            .neighbours(p, &DIRS4)
            .filter(|&n| region[n] != CRYSTAL)
            .collect::<Vec<_>>()
    });
    let reachable = |kind: u8| distances.keys().filter(|&&p| region[p] == kind).count();
    assert_eq!(reachable(ROBOT), 1, "robot at {robot:?} shares its area");
    assert_eq!(
        reachable(SHELTER),
        1,
        "robot at {robot:?} needs exactly one shelter"
    );
    distances
        .iter()
        .find(|&(&p, _)| region[p] == SHELTER)
        .map(|(_, &steps)| steps)
        .unwrap()
}

fn fewest_instructions(region: &Grid) -> usize {
    region
        .positions()
        .filter(|&p| region[p] == ROBOT)
        .map(|robot| steps_to_own_shelter(region, robot))
        .sum()
}

fn distances_to_shelter(region: &Grid) -> FxHashMap<Pos, usize> {
    let mut distances = FxHashMap::default();
    for shelter in region.positions().filter(|&p| region[p] == SHELTER) {
        let from_shelter = bfs(shelter, |&p| {
            region
                .neighbours(p, &DIRS4)
                .filter(|&n| region[n] != CRYSTAL)
                .collect::<Vec<_>>()
        });
        for (p, steps) in from_shelter {
            assert!(
                distances.insert(p, steps).is_none(),
                "{p:?} reaches two shelters"
            );
        }
    }
    distances
}

fn broadcast(region: &Grid, robots: &[Pos], direction: Pos) -> Vec<Pos> {
    robots
        .iter()
        .map(|&robot| {
            let next = add(robot, direction);
            if region[next] == CRYSTAL { robot } else { next }
        })
        .collect()
}

fn fewest_broadcasts(region: &Grid) -> usize {
    let to_shelter = distances_to_shelter(region);
    let at_least = |robots: &[Pos]| robots.iter().map(|p| to_shelter[p]).max().unwrap();
    let start: Vec<Pos> = region.positions().filter(|&p| region[p] == ROBOT).collect();
    let mut fewest = FxHashMap::from_iter([(start.clone(), 0)]);
    let mut queue = BinaryHeap::from([Reverse((at_least(&start), 0, start))]);
    while let Some(Reverse((_, steps, robots))) = queue.pop() {
        if steps > fewest[&robots] {
            continue;
        }
        if at_least(&robots) == 0 {
            return steps;
        }
        for direction in DIRS4 {
            let moved = broadcast(region, &robots, direction);
            if fewest.get(&moved).is_none_or(|&known| steps + 1 < known) {
                fewest.insert(moved.clone(), steps + 1);
                queue.push(Reverse((steps + 1 + at_least(&moved), steps + 1, moved)));
            }
        }
    }
    panic!("the robots can never all reach shelters")
}

fn regions(input: &str) -> Vec<Grid> {
    input.trim().split("\n\n").map(Grid::parse).collect()
}

fn part1(input: &str) -> usize {
    regions(input).iter().map(fewest_instructions).product()
}

fn part2(input: &str) -> usize {
    regions(input).iter().map(fewest_broadcasts).product()
}

fn main() {
    let input = read_input!();
    timed("Part 1", || part1(&input));
    timed("Part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
"#;

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 48384);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 21 * 16 * 34);
    }
}
