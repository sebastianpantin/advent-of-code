use aoc::*;

fn parse(input: &str) -> FxHashMap<u64, Vec<u64>> {
    let mut wires: FxHashMap<u64, Vec<u64>> = FxHashMap::default();
    for line in input.lines() {
        let (light, others) = line.split_once('-').unwrap();
        let light = light.parse().unwrap();
        for other in others.split(',') {
            let other = other.parse().unwrap();
            wires.entry(light).or_default().push(other);
            wires.entry(other).or_default().push(light);
        }
    }
    for neighbours in wires.values_mut() {
        neighbours.sort_unstable();
        neighbours.dedup();
    }
    wires
}

fn distance_from_edge(wires: &FxHashMap<u64, Vec<u64>>) -> FxHashMap<u64, usize> {
    let mut distance: FxHashMap<u64, usize> = wires
        .iter()
        .filter(|(_, neighbours)| neighbours.len() < 4)
        .map(|(&light, _)| (light, 0))
        .collect();
    let mut queue: VecDeque<u64> = distance.keys().copied().collect();
    while let Some(light) = queue.pop_front() {
        let d = distance[&light];
        for &next in &wires[&light] {
            if !distance.contains_key(&next) {
                distance.insert(next, d + 1);
                queue.push_back(next);
            }
        }
    }
    distance
}

fn part1(input: &str) -> u64 {
    let distance = distance_from_edge(&parse(input));
    let deepest = *distance.values().max().unwrap();
    let middle: Vec<u64> = distance
        .iter()
        .filter(|&(_, &d)| d == deepest)
        .map(|(&light, _)| light)
        .collect();
    assert_eq!(middle.len(), 1);
    middle[0]
}

type Point = (i64, i64);

fn unplaced_neighbour(
    wires: &FxHashMap<u64, Vec<u64>>,
    placed: &FxHashSet<u64>,
    light: u64,
    keep: impl Fn(u64) -> bool,
) -> u64 {
    let candidates: Vec<u64> = wires[&light]
        .iter()
        .copied()
        .filter(|n| !placed.contains(n) && keep(*n))
        .collect();
    assert_eq!(candidates.len(), 1);
    candidates[0]
}

fn layout(wires: &FxHashMap<u64, Vec<u64>>) -> FxHashMap<u64, Point> {
    let size = (wires.len() as f64).sqrt().round() as usize;
    assert_eq!(size * size, wires.len());
    let on_border = |light: u64| wires[&light].len() < 4;

    let corner = *wires.keys().find(|&&l| wires[&l].len() == 2).unwrap();
    let mut placed = FxHashSet::from_iter([corner, wires[&corner][0]]);
    let mut top_row = vec![corner, wires[&corner][0]];
    while top_row.len() < size {
        let next = unplaced_neighbour(wires, &placed, *top_row.last().unwrap(), on_border);
        placed.insert(next);
        top_row.push(next);
    }

    let mut rows = vec![top_row];
    while rows.len() < size {
        let row: Vec<u64> = rows
            .last()
            .unwrap()
            .iter()
            .map(|&above| unplaced_neighbour(wires, &placed, above, |_| true))
            .collect();
        placed.extend(&row);
        rows.push(row);
    }

    rows.iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.iter()
                .enumerate()
                .map(move |(c, &l)| (l, (r as i64, c as i64)))
        })
        .collect()
}

fn orientations() -> [fn(Point) -> Point; 8] {
    [
        |(r, c)| (r, c),
        |(r, c)| (r, -c),
        |(r, c)| (-r, c),
        |(r, c)| (-r, -c),
        |(r, c)| (c, r),
        |(r, c)| (c, -r),
        |(r, c)| (-c, r),
        |(r, c)| (-c, -r),
    ]
}

fn place(positions: &FxHashMap<u64, Point>, anchors: [(u64, Point); 3], light: u64) -> Point {
    let placements: Vec<Point> = orientations()
        .into_iter()
        .filter_map(|turn| {
            let (first, (x, y)) = anchors[0];
            let (r, c) = turn(positions[&first]);
            let shift = |(r2, c2): Point| (r2 + x - r, c2 + y - c);
            anchors
                .iter()
                .all(|&(l, target)| shift(turn(positions[&l])) == target)
                .then(|| shift(turn(positions[&light])))
        })
        .collect();
    assert_eq!(placements.len(), 1);
    placements[0]
}

fn position_of(input: &str, anchors: [(u64, Point); 3], light: u64) -> String {
    let (x, y) = place(&layout(&parse(input)), anchors, light);
    format!("{x},{y}")
}

fn part2(input: &str) -> String {
    position_of(input, [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))], 2026)
}

fn main() {
    let input = read_input!();
    timed("Part 1", || part1(&input));
    timed("Part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
"#;

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    fn part2_example() {
        assert_eq!(
            position_of(EXAMPLE, [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))], 7),
            "12,22"
        );
    }
}
