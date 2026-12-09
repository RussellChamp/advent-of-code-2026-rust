advent_of_code::solution!(6);
use std::collections::HashMap;

use itertools::Itertools;
use regex::regex;

#[derive(Debug)]
struct Light {
    #[allow(unused)]
    id: u64,
    connections: Vec<u64>
}

fn parse_manual(input: &str) -> HashMap<u64, Light> {
    // let mut lights = HashMap::new();
    // lines will look like `5-7,6,2`
    let light_re = regex!(r"(\d+)-(.+)");
    input.lines().fold(HashMap::new(), |mut lights, line| {
        if ! light_re.is_match(line) {
            lights
        } else {
            let light_cap = light_re.captures(line).unwrap();
            let id = light_cap.get(1).unwrap().as_str().parse::<u64>().unwrap();
            let connections = light_cap.get(2).unwrap().as_str().split(",").map(|c| c.parse::<u64>().unwrap()).collect_vec();

            for &connection in &connections {
                if !lights.contains_key(&connection) {
                    let light = Light { id: connection, connections: vec![id] };
                    lights.insert(connection, light);
                } else {
                    let light = lights.get_mut(&connection).unwrap();
                    light.connections.push(id);
                }
            }

            if !lights.contains_key(&id) {
                let light = Light { id, connections };
                lights.insert(id, light);
            } else {
                let light = lights.get_mut(&id).unwrap();
                light.connections.extend(connections);

            }

            lights
        }
    })
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut lights = parse_manual(input);

    // println!("Parsed {} lights!", lights.len());
    let mut lights_vec = lights.iter().collect_vec();
    lights_vec.sort_by(|(a, _), (b, _)| a.cmp(b));

    let grid_width = (lights.len() as f64).sqrt();
    if grid_width.fract() == 0.0 {
        // println!("Grid should be {}x{} size!", grid_width, grid_width);
    } else {
        println!("!! Grid size ({}) does not result in perfect square!", lights.len());
        return None;
    }

    // attempt to find the central light
    // the central light will be connected to ALL adjacent lights (eg it will have 4 connections)
    // we don't need to to try and build the graph ourselves
    // instead, iteratively prune off all lights that have fewer than 4 connections until we only have 1 connection left

    while lights.len() > 1 {
        let removed_lights = lights.extract_if(|_, light| {
            light.connections.iter().len() < 4
        }).map(|(id, _)| id).collect_vec();

        // for the remaining lights, remove any connections they had to removed_lights
        for (_, light) in &mut lights {
            light.connections.retain(|id| !removed_lights.contains(id));
        }
    }

    let keys = lights.keys().collect_vec();
    let central_light = keys.first().unwrap();

    Some(**central_light)
}

pub fn part_two(_input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
