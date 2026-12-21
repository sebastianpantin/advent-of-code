use aoc::*;

enum Operation {
    Add(i64),
    SubtractFrom(i64),
}

enum Condition {
    Always,
    Below(i64),
    Above(i64),
}

struct Instruction {
    operation: Operation,
    condition: Condition,
}

impl Instruction {
    fn parse(line: &str) -> Self {
        let (operation, condition) = match line.split_once(" if acc ") {
            Some((operation, condition)) => (operation, Some(condition)),
            None => (line, None),
        };
        let operation = operation.strip_prefix("acc = ").unwrap();
        let operation = match operation.strip_prefix("acc + ") {
            Some(x) => Operation::Add(x.parse().unwrap()),
            None => {
                Operation::SubtractFrom(operation.strip_suffix(" - acc").unwrap().parse().unwrap())
            }
        };
        let condition = match condition.map(|c| c.split_once(' ').unwrap()) {
            None => Condition::Always,
            Some(("<", y)) => Condition::Below(y.parse().unwrap()),
            Some((">", y)) => Condition::Above(y.parse().unwrap()),
            Some((other, _)) => panic!("unknown comparison {other}"),
        };
        Instruction {
            operation,
            condition,
        }
    }

    fn applies(&self, acc: i64) -> bool {
        match self.condition {
            Condition::Always => true,
            Condition::Below(y) => acc < y,
            Condition::Above(y) => acc > y,
        }
    }

    fn run(&self, acc: i64) -> i64 {
        if !self.applies(acc) {
            return acc;
        }
        match self.operation {
            Operation::Add(x) => acc + x,
            Operation::SubtractFrom(x) => x - acc,
        }
    }
}

fn parse(input: &str) -> Vec<Instruction> {
    input.lines().map(Instruction::parse).collect()
}

fn location(program: &[Instruction], item: i64) -> i64 {
    program
        .iter()
        .fold(item, |acc, instruction| instruction.run(acc))
}

fn part1(input: &str) -> i64 {
    location(&parse(input), 2026)
}

const FAR_BELOW: i128 = -(1 << 100);
const FAR_ABOVE: i128 = 1 << 100;

type Interval = (i128, i128);

fn overlap((a_low, a_high): Interval, (b_low, b_high): Interval) -> Option<Interval> {
    let (low, high) = (a_low.max(b_low), a_high.min(b_high));
    (low <= high).then_some((low, high))
}

fn merge(mut intervals: Vec<Interval>) -> Vec<Interval> {
    intervals.sort_unstable();
    let mut merged: Vec<Interval> = Vec::with_capacity(intervals.len());
    for (low, high) in intervals {
        match merged.last_mut() {
            Some(last) if low <= last.1 + 1 => last.1 = last.1.max(high),
            _ => merged.push((low, high)),
        }
    }
    merged
}

impl Condition {
    fn true_for(&self) -> Interval {
        match *self {
            Condition::Always => (FAR_BELOW, FAR_ABOVE),
            Condition::Below(y) => (FAR_BELOW, y as i128 - 1),
            Condition::Above(y) => (y as i128 + 1, FAR_ABOVE),
        }
    }

    fn false_for(&self) -> Option<Interval> {
        match *self {
            Condition::Always => None,
            Condition::Below(y) => Some((y as i128, FAR_ABOVE)),
            Condition::Above(y) => Some((FAR_BELOW, y as i128)),
        }
    }
}

impl Operation {
    fn undo(&self, (low, high): Interval) -> Interval {
        match *self {
            Operation::Add(x) => (low - x as i128, high - x as i128),
            Operation::SubtractFrom(x) => (x as i128 - high, x as i128 - low),
        }
    }
}

impl Instruction {
    fn inputs_giving(&self, outputs: Interval) -> impl Iterator<Item = Interval> {
        let ran = overlap(self.operation.undo(outputs), self.condition.true_for());
        let skipped = self
            .condition
            .false_for()
            .and_then(|skipping| overlap(outputs, skipping));
        ran.into_iter().chain(skipped)
    }
}

fn inputs_producing(program: &[Instruction], wanted: i64) -> i128 {
    let wanted = wanted as i128;
    let inputs = program
        .iter()
        .rev()
        .fold(vec![(wanted, wanted)], |outputs, instruction| {
            merge(
                outputs
                    .into_iter()
                    .flat_map(|interval| instruction.inputs_giving(interval))
                    .collect(),
            )
        });
    assert!(
        inputs
            .iter()
            .all(|&(low, high)| FAR_BELOW < low && high < FAR_ABOVE),
        "infinitely many inputs give {wanted}"
    );
    inputs.iter().map(|(low, high)| high - low + 1).sum()
}

fn part2(input: &str) -> i128 {
    inputs_producing(&parse(input), 2026)
}

fn main() {
    let input = read_input!();
    timed("Part 1", || part1(&input));
    timed("Part 2", || part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
"#;

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 3545);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 40);
    }
}
