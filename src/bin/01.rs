advent_of_code::solution!(1);
use itertools::Itertools;
use std::cmp::Ordering;

fn get_results(
    input: &str,
    cmp: impl FnMut(&(&u64, &usize), &(&u64, &usize)) -> Ordering,
) -> Option<u64> {
    let result = input
        .lines()
        .map(|l| l.parse::<u64>().unwrap())
        .counts()
        .iter()
        .sorted_by(cmp)
        .take(3)
        .map(|(key, _)| key)
        .product();

    Some(result)
}

pub fn part_one(input: &str) -> Option<u64> {
    get_results(input, |(_, value1), (_, value2)| value2.cmp(value1))
}

pub fn part_two(input: &str) -> Option<u64> {
    get_results(input, |(_, value1), (_, value2)| value1.cmp(value2))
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
