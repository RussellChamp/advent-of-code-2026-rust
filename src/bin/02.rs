advent_of_code::solution!(2);

#[repr(u64)]
#[derive(Clone, Copy)]
enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}
const TOTAL_COLORS: u64 = 6;

fn parse_waypoint(c: char) -> Option<Waypoint> {
    match c {
        'r' => Some(Waypoint::Red),
        'o' => Some(Waypoint::Orange),
        'y' => Some(Waypoint::Yellow),
        'g' => Some(Waypoint::Green),
        'b' => Some(Waypoint::Blue),
        'v' => Some(Waypoint::Violet),
        _ => None,
    }
}

fn parse_step(c: char) -> Option<u64> {
    match c {
        'r' => Some(0),
        'v' => Some(1),
        'b' => Some(2),
        'g' => Some(3),
        'y' => Some(4),
        'o' => Some(5),
        _ => None,
    }
}

fn loop_modulo(start: u64, end: u64, loop_size: u64) -> u64 {
    (end + loop_size - start - 1) % loop_size + 1
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut total_distance = 0;
    let mut last_waypoint = Waypoint::Red;
    for next_waypoint in input.chars().map(parse_waypoint) {
        // break once we try to parse the endline
        if next_waypoint.is_none() {
            break;
        };
        let last = last_waypoint as u64;
        let next = next_waypoint.unwrap() as u64;
        let next_distance = loop_modulo(last, next, TOTAL_COLORS);
        total_distance += next_distance;
        last_waypoint = next_waypoint.unwrap();
    }

    Some(total_distance)
}

pub fn part_two(input: &str) -> Option<u64> {
    // to hit max distance, the rearranged program will be exceedingly simple:
    // * since we start on red, all other red instructions will be frontloaded and we will gain 6 steps per red instruction in the set
    // * once we run out of reds, the "next best" instruction will be violet. we'll only gain 5 steps when moving from the last red to the first violet
    //   but 6 steps for each violet after that
    // * the same principle applies when shifting from violet to blue (5 steps, and then 6 steps thereafter), blue to green, green to yellow,
    //   and then yellow to orange (at which point we have exhausted all possible instructions)
    // rather than do a lot of complicated logic, let us simply *assume* that each waypoint will give us 6 steps and consider the cases where that is not true
    // * when there are no red waypoints we will have to start directly processing the violet waypoints and lose *1* step
    // * when there are no violet, blue, green, yellow waypoints we move on to the next set of waypoints and also lose *1* step

    // total_steps =
    //      red_waypoints * 6
    //   violet_waypoints * 6 - 1
    //     blue_waypoints * 6 - 1
    //    green_waypoints * 6 - 1
    //   yellow_waypoints * 6 - 1
    //   orange_waypoints * 6 - 1

    // eg rybryb ==> rrbbyy
    //  2 * 6        | 12
    //  0 * 6 - 1    | -1
    //  2 * 6 - 1    | 11
    //  0 * 6 - 1    | -1
    //  2 * 6 - 1    | 11
    //  0 * 6 - 1    | -1 (WRONG!)
    //               | 31 (WRONG!, should be 32)

    // notice a mistake in our assumption here: the *1* step penalty only needs to be paid in the case that we actually do process those or future waypoint colors
    // eg an instruction set with only 10 red waypoints would have a total of 10 * 6 = 60 steps and not 10 * 6 - 5 = 55 steps
    // therefore we should scan the list of waypoints to find the "highest" waypoint that we will process and calculate the "lost steps" based on that
    //  [Red = 0, Violet = 1, Blue = 2, Green = 3, Yellow = 4, Orange = 5]

    // this can simplify our calculation even further to just
    // total_steps = total_waypoints * 6 - missing_steps
    let (total_waypoints, missing_steps) = input
        .chars()
        .filter_map(parse_step)
        .fold((0u64, 0u64), |(count, steps), step| {
            (count + 1, steps.max(step))
        });
    let total_steps = total_waypoints * 6 - missing_steps;

    Some(total_steps)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_loop_modulo() {
        assert_eq!(
            loop_modulo(Waypoint::Red as u64, Waypoint::Orange as u64, TOTAL_COLORS),
            1,
            "r => o"
        );
        assert_eq!(
            loop_modulo(Waypoint::Orange as u64, Waypoint::Blue as u64, TOTAL_COLORS),
            3,
            "o => b"
        );
        assert_eq!(
            loop_modulo(Waypoint::Blue as u64, Waypoint::Blue as u64, TOTAL_COLORS),
            6,
            "b => b"
        );
        assert_eq!(
            loop_modulo(Waypoint::Blue as u64, Waypoint::Violet as u64, TOTAL_COLORS),
            1,
            "b => v"
        );
        assert_eq!(
            loop_modulo(Waypoint::Violet as u64, Waypoint::Blue as u64, TOTAL_COLORS),
            5,
            "v => b"
        );
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two("rybryb"), Some(32), "rybryb");
        assert_eq!(part_two("rybryb\n"), Some(32), "rybryb<br>");
        assert_eq!(part_two("vrvbvg"), Some(33), "vrvbvg");
        assert_eq!(part_two("groovyyoyo"), Some(55), "groovyyoyo");
        assert_eq!(
            part_two("roygbvroygbvroygbv"),
            Some(103),
            "roygbvroygbvroygbv"
        );
    }
}
