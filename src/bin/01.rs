advent_of_code::solution!(1);
use itertools::Itertools;
use std::cmp::Ordering;
use std::collections::HashMap;

fn get_results(
    input: &str,
    cmp: impl FnMut(&(&u64, &u64), &(&u64, &u64)) -> Ordering,
) -> Option<u64> {
    let mut items_map = HashMap::new();
    for item_str in input.lines() {
        let item = item_str.parse::<u64>().ok()?;

        *items_map.entry(item).or_insert(0) += 1;
    }
    let result = items_map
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
