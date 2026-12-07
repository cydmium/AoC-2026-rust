use std::collections::HashMap;

advent_of_code::solution!(1);

fn sorted_counts(input: &str) -> Vec<(&str, u64)> {
    let mut counts: HashMap<&str, u64> = HashMap::new();

    for id in input.lines() {
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut sorted_ids: Vec<(&str, u64)> = counts.into_iter().collect();

    sorted_ids.sort_by_key(|a| a.1);
    sorted_ids
}

pub fn part_one(input: &str) -> Option<u64> {
    if let Some(last_three) = sorted_counts(input).last_chunk::<3>() {
        Some(
            last_three
                .iter()
                .map(|(id, _)| id.parse::<u64>().unwrap())
                .product(),
        )
    } else {
        None
    }
}

pub fn part_two(input: &str) -> Option<u64> {
    if let Some(first_three) = sorted_counts(input).first_chunk::<3>() {
        Some(
            first_three
                .iter()
                .map(|(id, _)| id.parse::<u64>().unwrap())
                .product(),
        )
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
