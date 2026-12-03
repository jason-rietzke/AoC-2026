use aoc::timed;

aoc::main!(part1, part2);

fn part1(input: &str) -> u64 {
    let map = parse(input);
    let mut counter = 0;
    let mut hits = vec![0u64; map.width];

    for y in 0..map.height {
        let row = map.row(y);
        hits.fill(0);

        let mut start = 0;
        while let Some(last) = next_tree(row, start) {
            // run to the next tree, check, repeat until the end of the line
            let mut x = last + 1;
            while let Some(next) = next_tree(row, x) {
                let distance = next - last;
                let down = y + distance;
                if down >= map.height {
                    break;
                }
                // same distance down, then from there to the right again
                if map.is_tree(last, down) && map.is_tree(last + distance, down) {
                    hits[last] += 1;
                }
                x = next + 1;
            }
            start = last + 1;
        }
        counter += hits.iter().sum::<u64>();
    }
    counter
}

fn next_tree(row: &[u8], from: usize) -> Option<usize> {
    row[from..]
        .iter()
        .position(|&tile| tile == b'#')
        .map(|offset| from + offset)
}

fn part2(input: &str) -> u64 {
    let map = parse(input);
    let trees = tree_positions(&map);
    let mut counter = 0;

    for (index, start) in trees.iter().enumerate() {
        for partner in &trees[index + 1..] {
            // trees are row-major, so the partner is never above the start
            let edge_y = partner.y - start.y;
            if edge_y > start.x {
                break;
            }
            // count every square once: only edges pointing right (edge_x > 0, edge_y >= 0)
            if partner.x <= start.x {
                continue;
            }
            let edge_x = partner.x - start.x;
            let corner_y = partner.y + edge_x;
            if corner_y >= map.height || partner.x < edge_y {
                continue;
            }

            let start_corner = map.is_tree(start.x - edge_y, start.y + edge_x);
            let partner_corner = map.is_tree(partner.x - edge_y, corner_y);
            counter += (start_corner & partner_corner) as u64;
        }
    }

    counter
}

struct Tree {
    x: usize,
    y: usize,
}

#[timed]
fn tree_positions(map: &Map) -> Vec<Tree> {
    let mut trees = Vec::new();
    for y in 0..map.height {
        for (x, &tile) in map.row(y).iter().enumerate() {
            if tile == b'#' {
                trees.push(Tree { x, y });
            }
        }
    }
    trees
}

/// The map read straight from the input text: row `y` starts at `y * stride`.
struct Map<'a> {
    bytes: &'a [u8],
    width: usize,
    height: usize,
    /// width + length of the line break
    stride: usize,
}

impl Map<'_> {
    fn row(&self, y: usize) -> &[u8] {
        let row_start = y * self.stride;
        &self.bytes[row_start..row_start + self.width]
    }

    fn is_tree(&self, x: usize, y: usize) -> bool {
        self.bytes[y * self.stride + x] == b'#'
    }
}

#[timed]
fn parse(input: &str) -> Map<'_> {
    let bytes = input.as_bytes();
    let width = bytes
        .iter()
        .position(|&b| b == b'\n' || b == b'\r')
        .unwrap_or(bytes.len());
    let line_break = match bytes.get(width) {
        Some(b'\r') => 2,
        Some(_) => 1,
        None => 0,
    };
    let stride = width + line_break;
    let height = (bytes.len() + line_break) / stride;

    let map = Map {
        bytes,
        width,
        height,
        stride,
    };
    for y in 0..height {
        let row_end = y * stride + width;
        let is_last = y + 1 == height;
        assert!(
            row_end <= bytes.len() && (is_last || matches!(bytes[row_end], b'\n' | b'\r')),
            "map line {y} does not have the expected width {width}"
        );
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_1() {
        assert_eq!(
            part1(
                "#.###
.##.#
##.##
.#.#.
.##.#"
            ),
            1
        );
    }
    #[test]
    fn test_part1_2() {
        assert_eq!(
            part1(
                ".##..
.##.#
.....
#.##.
..##."
            ),
            2
        );
    }
    #[test]
    fn test_part1_3() {
        assert_eq!(
            part1(
                "#.#.#
.....
#.#.#
.....
#.#.#"
            ),
            5
        );
    }
    #[test]
    fn test_part1_4() {
        assert_eq!(
            part1(
                "#####
#####
#####
#####
#####"
            ),
            30
        );
    }

    #[test]
    fn test_part2_1() {
        assert_eq!(
            part2(
                "#...#
.....
.....
.....
#...#"
            ),
            1
        );
    }
    #[test]
    fn test_part2_2() {
        assert_eq!(
            part2(
                ".#...
....#
.....
#....
...#."
            ),
            1
        );
    }
    #[test]
    fn test_part2_3() {
        assert_eq!(
            part2(
                "..#..
.....
#...#
.....
..#.."
            ),
            1
        );
    }
    #[test]
    fn test_part2_4() {
        assert_eq!(
            part2(
                "....#..
.......
#......
.......
......#
.......
..#...."
            ),
            1
        );
    }
    #[test]
    fn test_part2_5() {
        assert_eq!(
            part2(
                "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"
            ),
            6
        );
    }
    #[test]
    fn test_part2_6() {
        assert_eq!(
            part2(
                "..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
            ),
            6
        );
    }
    #[test]
    fn test_part2_7() {
        assert_eq!(
            part2(
                "#.###
.##.#
##.##
.#.#.
.##.#"
            ),
            5
        );
    }
    #[test]
    fn test_part2_8() {
        assert_eq!(
            part2(
                "#######
#######
#######
#######
#######
#######
#######"
            ),
            196
        );
    }
}
