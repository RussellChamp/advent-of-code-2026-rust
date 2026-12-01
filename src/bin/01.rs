advent_of_code::solution!(1);
use std::collections::HashMap;
use itertools::Itertools;
use std::cmp::Ordering;

fn get_results(input: &str, cmp: impl FnMut(&(&&str, &u64), &(&&str, &u64)) -> Ordering) -> Option<u64> {
        let mut items_map = HashMap::new();
    for item in input.lines() {
        let new_val = if items_map.contains_key(&item) { items_map.get(&item).unwrap() + 1 } else { 1u64 };
        items_map.insert(item, new_val);
    }
    let result = items_map.iter().sorted_by(cmp).take(3).fold(1u64, |total, (key, _)| {  key.parse::<u64>().unwrap() * total });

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
