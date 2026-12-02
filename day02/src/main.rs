aoc::main!(part1, part2);

const INVALID: u8 = u8::MAX;
const COLOR: [u8; 256] = {
    let mut t = [INVALID; 256];
    t[b'r' as usize] = 0;
    t[b'o' as usize] = 1;
    t[b'y' as usize] = 2;
    t[b'g' as usize] = 3;
    t[b'b' as usize] = 4;
    t[b'v' as usize] = 5;
    t
};

fn part1(input: &str) -> u32 {
    let mut dist_sum = 0;
    let mut prev = 0;
    for &b in input.as_bytes() {
        let cur = COLOR[b as usize];
        dist_sum += distance(&prev, &cur) as u32;
        prev = cur;
    }
    dist_sum
}

fn part2(input: &str) -> u32 {
    let mut collection = [0u32; 6];
    for &b in input.as_bytes() {
        collection[COLOR[b as usize] as usize] += 1;
    }

    let mut dist_sum: u32 = 0;
    let mut prev_color = 0;
    for step in [0u8, 5, 4, 3, 2, 1] {
        // R V B G Y O
        let v = collection[step as usize];
        if v > 0 {
            dist_sum += distance(&prev_color, &step) as u32;
            dist_sum += (v - 1) * distance(&step, &step) as u32;
            prev_color = step;
        }
    }
    dist_sum
}

fn distance(start: &u8, end: &u8) -> u8 {
    if *end > *start {
        *end - *start
    } else {
        *end + 6 - *start
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_1() {
        assert_eq!(part1("obbvb"), 16);
    }
    #[test]
    fn test_part1_2() {
        assert_eq!(part1("roygbv"), 11);
    }
    #[test]
    fn test_part1_3() {
        assert_eq!(part1("vbgyor"), 30);
    }
    #[test]
    fn test_part1_4() {
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn test_part2_1() {
        assert_eq!(part2("rybryb"), 32);
    }
    #[test]
    fn test_part2_2() {
        assert_eq!(part2("vrvbvg"), 33);
    }
    #[test]
    fn test_part2_3() {
        assert_eq!(part2("groovyyoyo"), 55);
    }
    #[test]
    fn test_part2_4() {
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
