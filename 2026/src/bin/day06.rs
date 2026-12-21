use aoc::*;

struct Wires {
    neighbours: Vec<[usize; 4]>,
    degree: Vec<usize>,
    lights: Vec<usize>,
}

impl Wires {
    fn parse(input: &str) -> Self {
        let mut pairs = Vec::new();
        let (mut light, mut number) = (0, 0);
        for byte in input.trim_end().bytes().chain([b'\n']) {
            match byte {
                b'-' => {
                    light = number;
                    number = 0;
                }
                b',' | b'\n' => {
                    pairs.push((light, number));
                    number = 0;
                }
                digit => number = number * 10 + (digit - b'0') as usize,
            }
        }
        let size = pairs.iter().map(|&(a, b)| a.max(b)).max().unwrap() + 1;
        let mut wires = Wires {
            neighbours: vec![[0; 4]; size],
            degree: vec![0; size],
            lights: Vec::new(),
        };
        for (a, b) in pairs {
            wires.connect(a, b);
            wires.connect(b, a);
        }
        wires.lights = (0..size).filter(|&l| wires.degree[l] > 0).collect();
        wires
    }

    fn connect(&mut self, from: usize, to: usize) {
        if !self.of(from).contains(&to) {
            self.neighbours[from][self.degree[from]] = to;
            self.degree[from] += 1;
        }
    }

    fn of(&self, light: usize) -> &[usize] {
        &self.neighbours[light][..self.degree[light]]
    }

    fn on_border(&self, light: usize) -> bool {
        self.degree[light] < 4
    }
}

fn distance_from_edge(wires: &Wires) -> Vec<usize> {
    let mut distance = vec![usize::MAX; wires.degree.len()];
    let mut queue = VecDeque::new();
    for &light in wires.lights.iter().filter(|&&l| wires.on_border(l)) {
        distance[light] = 0;
        queue.push_back(light);
    }
    while let Some(light) = queue.pop_front() {
        for &next in wires.of(light) {
            if distance[next] == usize::MAX {
                distance[next] = distance[light] + 1;
                queue.push_back(next);
            }
        }
    }
    distance
}

fn part1(input: &str) -> usize {
    let wires = Wires::parse(input);
    let distance = distance_from_edge(&wires);
    let deepest = wires.lights.iter().map(|&l| distance[l]).max().unwrap();
    let middle: Vec<usize> = wires
        .lights
        .iter()
        .copied()
        .filter(|&l| distance[l] == deepest)
        .collect();
    assert_eq!(middle.len(), 1);
    middle[0]
}

type Point = (i64, i64);

fn unplaced_neighbour(
    wires: &Wires,
    placed: &[bool],
    light: usize,
    keep: impl Fn(usize) -> bool,
) -> usize {
    let mut candidates = wires
        .of(light)
        .iter()
        .copied()
        .filter(|&n| !placed[n] && keep(n));
    let found = candidates.next().unwrap();
    assert!(candidates.next().is_none());
    found
}

fn layout(wires: &Wires) -> Vec<Point> {
    let size = (wires.lights.len() as f64).sqrt().round() as usize;
    assert_eq!(size * size, wires.lights.len());

    let corner = *wires
        .lights
        .iter()
        .find(|&&l| wires.degree[l] == 2)
        .unwrap();
    let mut placed = vec![false; wires.degree.len()];
    let mut top_row = vec![corner, wires.of(corner)[0]];
    for &l in &top_row {
        placed[l] = true;
    }
    while top_row.len() < size {
        let last = *top_row.last().unwrap();
        let next = unplaced_neighbour(wires, &placed, last, |l| wires.on_border(l));
        placed[next] = true;
        top_row.push(next);
    }

    let mut positions = vec![(0, 0); wires.degree.len()];
    let mut row = top_row;
    for r in 0..size {
        for (c, &l) in row.iter().enumerate() {
            positions[l] = (r as i64, c as i64);
        }
        if r + 1 < size {
            row = row
                .iter()
                .map(|&above| unplaced_neighbour(wires, &placed, above, |_| true))
                .collect();
            for &l in &row {
                placed[l] = true;
            }
        }
    }
    positions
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

fn place(positions: &[Point], anchors: [(usize, Point); 3], light: usize) -> Point {
    let placements: Vec<Point> = orientations()
        .into_iter()
        .filter_map(|turn| {
            let (first, (x, y)) = anchors[0];
            let (r, c) = turn(positions[first]);
            let shift = |(r2, c2): Point| (r2 + x - r, c2 + y - c);
            anchors
                .iter()
                .all(|&(l, target)| shift(turn(positions[l])) == target)
                .then(|| shift(turn(positions[light])))
        })
        .collect();
    assert_eq!(placements.len(), 1);
    placements[0]
}

fn position_of(input: &str, anchors: [(usize, Point); 3], light: usize) -> String {
    let (x, y) = place(&layout(&Wires::parse(input)), anchors, light);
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
