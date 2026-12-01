use aoc::timed;

aoc::main!(part1, part2);

const CAPACITY: usize = 1000;

struct Collection {
    values: Vec<i16>,
    counts: Vec<i16>,
}

#[timed]
fn part1(input: &str) -> i64 {
    let lines = parse(input);
    let mut collection = collect(&lines);
    sort(&mut collection);
    collection.values[..3].iter().map(|&v| v as i64).product()
}

#[timed]
fn part2(input: &str) -> i64 {
    let lines = parse(input);
    let mut collection = collect(&lines);
    sort(&mut collection);
    let len = collection.values.len();
    collection.values[len - 3..].iter().map(|&v| v as i64).product()
}

#[timed]
fn collect(input: &[i16]) -> Collection {
    let mut values = vec![0; CAPACITY];
    let mut counts = vec![0; CAPACITY];
    for &value in input {
        values[value as usize] = value;
        counts[value as usize] += 1;
    }
    Collection { values, counts }
}

#[timed]
fn sort(collection: &mut Collection) {
    let Collection { values, counts } = collection;

    let mut order: Vec<usize> = (0..values.len()).collect();
    order.sort_unstable_by(|&a, &b| counts[b].cmp(&counts[a]).then(values[a].cmp(&values[b])));
    *values = order.iter().map(|&i| values[i]).collect();
    *counts = order.iter().map(|&i| counts[i]).collect();

    let len = counts.partition_point(|&count| count > 0);
    values.truncate(len);
    counts.truncate(len);
    values.shrink_to_fit();
    counts.shrink_to_fit();
}

/// Every function annotated with `#[timed]` shows up in the timing tree.
/// For ad-hoc sections use `aoc::time("label", || ...)` or `let _s = aoc::span("label");`.
#[timed]
fn parse(input: &str) -> Vec<i16> {
    input.lines().map(|l| l.parse().unwrap()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
