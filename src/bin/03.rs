use std::cmp;

advent_of_code::solution!(3);

fn create_map(input: &str) -> Vec<Vec<bool>> {
    let mut output: Vec<Vec<bool>> = Vec::new();
    for line in input.lines() {
        output.push(
            line.chars()
                .map(|c| match c {
                    '.' => false,
                    '#' => true,
                    _ => unreachable!(),
                })
                .collect(),
        );
    }
    output
}

pub fn part_one(input: &str) -> Option<u64> {
    let map = create_map(input);
    let m = map.len();
    let n = map[0].len();
    let mut count = 0;
    for i in 0..m - 1 {
        for j in 0..n - 1 {
            if map[i][j] {
                let max_size = cmp::min(m - i, n - j);
                for k in 1..max_size {
                    count += (map[i + k][j] && map[i][j + k] && map[i + k][j + k]) as u64
                }
            }
        }
    }
    Some(count)
}

pub fn part_two(input: &str) -> Option<u64> {
    let map = create_map(input);
    let m = map.len();
    let n = map[0].len();
    let mut count = 0;
    for i in 0..m - 1 {
        for j in 0..n - 1 {
            if map[i][j] {
                let max_size = cmp::min(m - i, n - j);
                for k in 1..max_size {
                    count += (map[i + k][j] && map[i][j + k] && map[i + k][j + k]) as u64
                }
                if j == 0 {
                    continue;
                }
                let max_x = cmp::min(n - j, m - i - 1);
                for x in 1..max_x {
                    let max_y = cmp::min(j + 1, n - i - x);
                    for y in 1..max_y {
                        let c1 = (j + x, i + y);
                        let c2 = (j + x - y, i + x + y);
                        let c3 = (j - y, i + x);
                        let square = map[c1.1][c1.0] && map[c2.1][c2.0] && map[c3.1][c3.0];
                        count += square as u64;
                    }
                }
            }
        }
    }
    Some(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(6));
    }
}
