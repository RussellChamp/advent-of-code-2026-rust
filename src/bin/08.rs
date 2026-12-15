advent_of_code::solution!(8);

use regex::regex;

fn parse_input(input: &str) -> Option<(&str, usize, usize)>{
    let input_re = regex!(r"Seed: (\w+)\nPassword start: (\d+)\nPassword length: (\d+)\n");
    let caps = input_re.captures(input).expect("Failed to parse input");

    let seed = caps.get(1)?.as_str();
    let start = caps.get(2)?.as_str().parse::<usize>().expect("Start value must be a number");
    let length = caps.get(3)?.as_str().parse::<usize>().expect("Length value must be a number");

    Some((seed, start, length))
}

fn pass_step(password: String, step_number: usize) -> String {
    let start = step_number - 1;
    let end = 2*step_number - 1;
    let extra_bits = password[start..end].chars().rev().collect::<String>();
    password + &extra_bits
}

pub fn part_one(input: &str) -> Option<String> {
    let (seed, start, length) = parse_input(input).expect("Failed to parse input!");
    // println!("Seed: {}, start: {}, length: {}", seed, start, length);

    let mut password: String = seed.to_string();
    let mut step_number = 1;

    while password.len() < start + length {
        password = pass_step(password, step_number);
        // println!("After step #{}, password is {}char long", step_number, password.len());
        step_number += 1;
    }

    let start_idx = start - 1;
    let end_idx = start_idx + length;
    let pass_password = &password[start_idx..end_idx];

    Some(pass_password.to_string())
}

pub fn part_two(_input: &str) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pass_step() {

        assert_eq!(pass_step("abcde".to_string(), 1), "abcdea", "step 1");
        assert_eq!(pass_step("abcdea".to_string(), 2), "abcdeacb", "step 2");
        assert_eq!(pass_step("abcdeacb".to_string(), 3), "abcdeacbedc", "step 3");
        assert_eq!(pass_step("abcdeacbedc".to_string(), 4), "abcdeacbedccaed", "step 4");
        assert_eq!(pass_step("abcdeacbedccaed".to_string(), 5), "abcdeacbedccaedebcae", "step 5");
        assert_eq!(pass_step("abcdeacbedccaedebcae".to_string(), 6), "abcdeacbedccaedebcaecdebca", "step 6");
        assert_eq!(pass_step("abcdeacbedccaedebcaecdebca".to_string(), 7), "abcdeacbedccaedebcaecdebcaaccdebc", "step 7");
        assert_eq!(pass_step("abcdeacbedccaedebcaecdebcaaccdebc".to_string(), 8), "abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb", "step 8");
        assert_eq!(pass_step("abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb".to_string(), 9), "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde", "step 9");
        assert_eq!(pass_step("abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde".to_string(), 10), "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd", "step 10");
        assert_eq!(pass_step("abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd".to_string(), 11), "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc", "step 11");
    }
    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
