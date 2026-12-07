use std::{collections::HashMap, fmt};

advent_of_code::solution!(2);

#[derive(Debug, PartialEq, Eq)]
pub struct Answers<T>(pub Vec<T>);

impl<T: fmt::Display> fmt::Display for Answers<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0.len() == 1 {
            write!(f, "{}", self.0[0])
        } else {
            let formatted: Vec<String> = self.0.iter().map(|x| x.to_string()).collect();
            write!(f, "{}", formatted.join(", "))
        }
    }
}

#[derive(Copy, Clone)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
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
            _ => unreachable!(),
        }
    }
}

fn distance(c1: &Color, c2: &Color) -> u64 {
    let distance = *c2 as i32 - *c1 as i32;
    if distance <= 0 {
        (distance + 6) as u64
    } else {
        distance as u64
    }
}

pub fn part_one(input: &str) -> Option<Answers<u64>> {
    let mut output = Vec::with_capacity(3);
    for line in input.lines() {
        let chars: Vec<char> = std::iter::once('r').chain(line.chars()).collect();
        output.push(
            chars
                .windows(2)
                .map(|colors| (Color::from(colors[0]), Color::from(colors[1])))
                .fold(0, |acc, (c1, c2)| acc + distance(&c1, &c2)),
        );
    }
    Some(Answers(output))
}

pub fn part_two(input: &str) -> Option<Answers<u64>> {
    let mut output: Vec<u64> = Vec::with_capacity(3);
    for line in input.lines() {
        let mut counts: HashMap<char, u64> = HashMap::new();
        for c in line.chars() {
            *counts.entry(c).or_insert(0) += 1;
        }
        let mut total_distance: u64 = 0;
        let mut current_color = Color::Red;
        for key in ['r', 'v', 'b', 'g', 'y', 'o'] {
            let &count = counts.get(&key).unwrap_or(&0);
            if count > 0 {
                let next_color = Color::from(key);
                total_distance += distance(&current_color, &next_color) + (count - 1) * 6;
                current_color = next_color;
            }
        }
        output.push(total_distance);
    }
    Some(Answers(output))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(Answers(vec![11, 30, 35])));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(Answers(vec![33, 55, 103])));
    }
}
