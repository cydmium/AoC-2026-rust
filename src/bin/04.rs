advent_of_code::solution!(4);

#[derive(Copy, Clone, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

impl From<char> for Color {
    fn from(c: char) -> Self {
        match c {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            '?' => Color::Unknown,
            _ => unreachable!(),
        }
    }
}

impl Color {
    fn matches(self, c2: &Self) -> bool {
        self == Color::Unknown || *c2 == Color::Unknown || self == *c2
    }
}
//
// impl PartialEq for Color {
//     fn eq(&self, other: &Self) -> bool {
//         match (self, other) {
//             (Color::Unknown, _) | (_, Color::Unknown) => true,
//             (Color::Red, Color::Red) => true,
//             (Color::Orange, Color::Orange) => true,
//             (Color::Yellow, Color::Yellow) => true,
//             (Color::Green, Color::Green) => true,
//             (Color::Blue, Color::Blue) => true,
//             (Color::Violet, Color::Violet) => true,
//             _ => false,
//         }
//     }
// }

fn combine_chunks(c1: &mut [Color], c2: &[Color]) {
    for (a, b) in c1.iter_mut().zip(c2) {
        if *a == Color::Unknown {
            *a = b.clone();
        }
    }
}

fn compute_barcode_len(line: &str) -> u64 {
    let barcode: Vec<Color> = line.chars().map(|c| Color::from(c)).collect();
    for len in 1..=line.len() {
        let mut chunks = barcode.chunks(len);
        let mut current_chunk = chunks.next().unwrap().to_vec();
        if chunks
            .map(|chunk| {
                let ret = current_chunk.iter().zip(chunk).all(|(a, b)| a.matches(b));
                combine_chunks(&mut *current_chunk, chunk);
                ret
            })
            .all(|ret| ret)
        {
            return len as u64;
        }
    }
    line.len() as u64
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(input.lines().map(|line| compute_barcode_len(line)).sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(compute_barcode_len(
        input.lines().collect::<String>().as_str(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(16));
    }
}
