advent_of_code::solution!(7);

use std::fmt;
use std::collections::{HashMap, HashSet};
use core::panic;
use regex::regex;

#[derive(Debug, PartialEq, Eq)]
pub struct Coordinate {
    x: u64,
    y: u64
}
impl fmt::Display for Coordinate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

struct Location {
    name:String,
    x: u64,
    y: u64
}

struct LocationRelative {
    name: String,
    relative_to: String,
    relative_x: i64,
    relative_y: i64
}

struct LocationBetween {
    name: String,
    between_start: String,
    between_end: String
}

fn parse_location_instructions(input: &str) -> (Vec<Location>, Vec<LocationRelative>, Vec<LocationBetween>) {
    let location_re = regex!(r"(\w+) is at (\d+),(\d+)");
    let location_relative_re = regex!(r"(\w+) is ([+-]\d+),([+-]\d+) from (\w+)");
    let location_between_re = regex!(r"(\w+) is between (\w+) and (\w+)");

    let mut locations: Vec<Location> = Vec::new();
    let mut locations_relative: Vec<LocationRelative> = Vec::new();
    let mut locations_between: Vec<LocationBetween> = Vec::new();

    for line in input.lines() {
        if location_re.is_match(line) {
            let caps = location_re.captures(line).unwrap();
            let name = caps.get(1).unwrap().as_str().to_string();
            let x = caps.get(2).unwrap().as_str().parse::<u64>().unwrap();
            let y = caps.get(3).unwrap().as_str().parse::<u64>().unwrap();
            let new_location = Location { name, x, y };
            locations.push(new_location);
        } else if location_relative_re.is_match(line) {
            let caps = location_relative_re.captures(line).unwrap();
            let name = caps.get(1).unwrap().as_str().to_string();
            let relative_x = caps.get(2).unwrap().as_str().parse::<i64>().unwrap();
            let relative_y = caps.get(3).unwrap().as_str().parse::<i64>().unwrap();
            let relative_to = caps.get(4).unwrap().as_str().to_string();
            let new_location_relative = LocationRelative { name, relative_to, relative_x, relative_y };
            locations_relative.push(new_location_relative);
        } else if location_between_re.is_match(line) {
            let caps = location_between_re.captures(line).unwrap();
            let name = caps.get(1).unwrap().as_str().to_string();
            let between_start = caps.get(2).unwrap().as_str().to_string();
            let between_end = caps.get(3).unwrap().as_str().to_string();
            let new_location_between = LocationBetween { name, between_start, between_end };
            locations_between.push(new_location_between);
        } else {
            panic!("Line does not match any input parsers! \"{}\"", line);
        }
    }

    (locations, locations_relative, locations_between)
}

enum LocationRuleAgent {
    Fixed(i64, i64),
    Relative(String, i64, i64),
    Between(String, String),
}

fn parse_location_instructions_agent(input: &str) -> HashMap<String, LocationRuleAgent> {
    let fixed_re = regex!(r"(\w+) is at (\d+),(\d+)");
    let relative_re = regex!(r"(\w+) is ([+-]\d+),([+-]\d+) from (\w+)");
    let between_re = regex!(r"(\w+) is between (\w+) and (\w+)");
    let mut rules = HashMap::new();

    for line in input.lines() {
        if let Some(caps) = fixed_re.captures(line) {
            rules.insert(
                caps[1].to_owned(),
                LocationRuleAgent::Fixed(caps[2].parse().unwrap(), caps[3].parse().unwrap()),
            );
        } else if let Some(caps) = relative_re.captures(line) {
            rules.insert(
                caps[1].to_owned(),
                LocationRuleAgent::Relative(
                    caps[4].to_owned(),
                    caps[2].parse().unwrap(),
                    caps[3].parse().unwrap(),
                ),
            );
        } else if let Some(caps) = between_re.captures(line) {
            rules.insert(
                caps[1].to_owned(),
                LocationRuleAgent::Between(caps[2].to_owned(), caps[3].to_owned()),
            );
        }
    }

    rules
}

fn resolve_location_agent(
    name: &str,
    rules: &HashMap<String, LocationRuleAgent>,
    resolved: &mut HashMap<String, (i64, i64)>,
    visiting: &mut HashSet<String>,
) -> Option<(i64, i64)> {
    if let Some(&location) = resolved.get(name) {
        return Some(location);
    }
    if !visiting.insert(name.to_owned()) {
        return None;
    }

    let result = match rules.get(name)? {
        LocationRuleAgent::Fixed(x, y) => Some((*x, *y)),
        LocationRuleAgent::Relative(relative_to, x, y) => {
            let (base_x, base_y) = resolve_location_agent(relative_to, rules, resolved, visiting)?;
            Some((base_x + x, base_y + y))
        }
        LocationRuleAgent::Between(start, end) => {
            let (start_x, start_y) = resolve_location_agent(start, rules, resolved, visiting)?;
            let (end_x, end_y) = resolve_location_agent(end, rules, resolved, visiting)?;
            Some(((start_x + end_x) / 2, (start_y + end_y) / 2))
        }
    }?;

    visiting.remove(name);
    resolved.insert(name.to_owned(), result);
    Some(result)
}

fn part_one_agent(input: &str) -> Option<Coordinate> {
    let rules = parse_location_instructions_agent(input);
    let mut resolved = HashMap::new();
    let mut visiting = HashSet::new();
    let (x, y) = resolve_location_agent(SHOVEL_NAME, &rules, &mut resolved, &mut visiting)?;

    Some(Coordinate {
        x: x.try_into().ok()?,
        y: y.try_into().ok()?,
    })
}

const SHOVEL_NAME: &str = "SHOVEL";
struct Task {
    relative_name: Option<String>,
    between_name: Option<String>
}

fn add_tasks(task_stack: &mut Vec<Task>, task_name: &str, locations_relative: &[LocationRelative], locations_between: &[LocationBetween]) {
    let task_name = task_name.into();
    // first check if the task has already been added to the stack and, if so, ignore it
    if task_stack.iter().find(|t| t.relative_name.as_deref() == Some(task_name) || t.between_name.as_deref() == Some(task_name)).is_some() { return; }

    let relative = locations_relative.iter().find(|l| l.name == task_name);
    if relative.is_some() {
        task_stack.push(Task { relative_name: Some(task_name.to_string()), between_name: None });

        // check if the location the task points to also needs to be resolved
        add_tasks(task_stack, &relative.unwrap().relative_to, locations_relative, locations_between);
    } else {
        let between = locations_between.iter().find(|l| l.name == task_name);
        if between.is_some() {
            task_stack.push(Task { relative_name: None, between_name: Some(task_name.to_string()) });
            add_tasks(task_stack, &between.unwrap().between_start, locations_relative, locations_between);
            add_tasks(task_stack, &between.unwrap().between_end, locations_relative, locations_between);
        }
    }
}

fn solve_relative_location(relative_location: &LocationRelative, locations: &[Location]) -> Option<Location> {
    let relative_to_location = locations.iter().find(|l| l.name == relative_location.relative_to);
    if relative_to_location.is_none() {
        // panic!("Relative location not found!");
        return None; // we'll push it back onto the stack and work on it later
    }
    let new_location = Location {
        name: relative_location.name.to_string(),
        x: ((relative_to_location.unwrap().x as i64) + relative_location.relative_x) as u64,
        y: ((relative_to_location.unwrap().y as i64) + relative_location.relative_y) as u64,
    };

    Some(new_location)
}

fn solve_between_location(between_location: &LocationBetween, locations: &[Location]) -> Option<Location> {
    let between_start_location = locations.iter().find(|l| l.name == between_location.between_start);
    let between_end_location = locations.iter().find(|l| l.name == between_location.between_end);

    if between_start_location.is_none() || between_end_location.is_none() {
        // panic!("Between locatios not found!");
        return None; // we'll push it back onto the stack and work on it later
    }
    // if we can't perfectly find the middle point between the two options, bail
    let combined_x = between_start_location?.x + between_end_location?.x;
    let combined_y = between_start_location?.y + between_end_location?.y;
    if combined_x % 2 == 1 || combined_y % 2 == 1 {
        panic!("Between location does not divide perfectly!");
    }

    let new_location = Location {
        name: between_location.name.to_string(),
        x: combined_x / 2,
        y: combined_y / 2
    };

    Some(new_location)
}

pub fn part_one(input: &str) -> Option<Coordinate> {
    let (mut locations, locations_relative, locations_between) = parse_location_instructions(input);

    // println!("Parsed {} locations, {} relative locations, and {} between locations", locations.len(), locations_relative.len(), locations_between.len());

    //let's find the shovel and then create a stack of locations that we need to determine. once we work that out, we'll move forward and determine them all
    let mut task_stack: Vec<Task> = Vec::new();
    add_tasks(&mut task_stack, SHOVEL_NAME, &locations_relative, &locations_between);

    // println!("Added {} tasks to the stack!", task_stack.len());

    // working in reverse,
    while let Some(task) = task_stack.pop() {
        if let Some(relative_name) = task.relative_name.as_deref() {
            let relative_location = locations_relative.iter().find(|l| l.name == relative_name).unwrap();
            if let Some(new_location) = solve_relative_location(relative_location, &locations) {
                // println!("Determined {}'s location to be at ({},{}) [({},{}) from {}]", new_location.name, new_location.x, new_location.y, relative_location.relative_x, relative_location.relative_y, relative_location.relative_to);
                locations.push(new_location);
            } else {
                task_stack.insert(0, task); // push it to the head of the stack for later processing
            }

        } else if let Some(between_name) = task.between_name.as_deref() {
            let between_location = locations_between.iter().find(|l| l.name == between_name).unwrap();
            if let Some(new_location) = solve_between_location(between_location, &locations) {
                // println!("Determined {}'s location to be at ({},{}) [between {} and {}]", new_location.name, new_location.x, new_location.y, between_location.between_start, between_location.between_end);
                locations.push(new_location);
            } else {
                task_stack.insert(0, task); // push it to the head of the stack for later processing
            }

        } else {
            panic!("Attempted to process invalid task!")
        }
    }

    // println!("Processed task stack!");
    let shovel_location = locations.iter().find(|l| l.name == SHOVEL_NAME)?;
    // println!("Shovel location is ({},{})", shovel_location.x, shovel_location.y);

    Some(Coordinate { x: shovel_location.x, y: shovel_location.y })
}

pub fn part_two(_input: &str) -> Option<Coordinate> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(Coordinate { x: 10185, y: 13797 }));
    }

    #[test]
    fn test_part_one_agent() {
        assert_eq!(part_one_agent(&advent_of_code::template::read_file("examples", DAY)), Some(Coordinate { x: 10185, y: 13797 }));
        assert_eq!(part_one_agent(&advent_of_code::template::read_file("inputs", DAY)), Some(Coordinate { x: 11331, y: 11094 }));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
