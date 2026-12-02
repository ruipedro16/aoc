use std::collections::HashMap;
use std::path::Path;
use std::{fs, println};

fn most_common_ids(numbers: &[u64]) -> Vec<u64> {
    let mut counts: HashMap<u64, u64> = HashMap::new();
    for &n in numbers {
        *counts.entry(n).or_insert(0) += 1;
    }

    let mut x: Vec<(u64, u64)> = counts.into_iter().collect();

    x.sort_by_key(|&(_, count)| count);

    x[x.len().saturating_sub(3)..]
        .iter()
        .map(|&(id, _)| id)
        .collect()
}

fn least_common_ids(numbers: &[u64]) -> Vec<u64> {
    let mut counts: HashMap<u64, u64> = HashMap::new();
    for &n in numbers {
        *counts.entry(n).or_insert(0) += 1;
    }

    let mut x: Vec<(u64, u64)> = counts.into_iter().collect();

    x.sort_by_key(|&(_, count)| count);

    x[0..3].iter().map(|&(id, _)| id).collect()
}

fn part_1(input: &[u64]) -> u64 {
    most_common_ids(input).iter().product()
}

fn part_2(input: &[u64]) -> u64 {
    least_common_ids(input).iter().product()
}


pub fn solve(path: impl AsRef<Path>) {
    let input: Vec<u64> = fs::read_to_string(path)
        .expect("Failed to read input file")
        .lines()
        .map(|line| line.trim().parse().expect("Invalid number in input"))
        .collect();

    println!("Day 01 - Part 1: {}", part_1(&input));
    println!("Day 01 - Part 2: {}", part_2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_most_common_ids() {
        let input: Vec<u64> = vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];
        let mut result = most_common_ids(&input);
        let mut expected = vec![57, 76, 43];
        result.sort();
        expected.sort();
        assert_eq!(result, expected);
    }

    #[test]
    fn example_least_common_ids() {
        let input: Vec<u64> = vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];
        let mut result = least_common_ids(&input);
        let mut expected = vec![45, 78, 55];
        result.sort();
        expected.sort();
        assert_eq!(result, expected);
    }

    #[test]
    fn example_part_1() {
        let input: Vec<u64> = vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];
        let result = part_1(&input);
        let expected: u64 = 186276;
        assert_eq!(result, expected);
    }

    #[test]
    fn example_part_2() {
        let input: Vec<u64> = vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];
        let result = part_2(&input);
        let expected: u64 = 193050;
        assert_eq!(result, expected);
    }
}
