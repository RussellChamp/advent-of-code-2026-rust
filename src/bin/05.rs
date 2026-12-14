advent_of_code::solution!(5);

use itertools::Itertools;
use regex::regex;
use std::collections::HashSet;

// define some first order functions that process input commands

// * `*[A]*`: When pressed, appends `A` to the displayed value.
fn append_x(x: impl Into<String>) -> impl Fn(&str) -> String {
    let x = x.into();
    move |input| if input == "0" { x.clone() } else { input.to_string() + &x }
}

// * `*[*A]*`: When pressed, multiplies the displayed value by `A`.
fn mult_x(x: u64) -> impl Fn(&str) -> String {
    move |input| {
        if input == "0" || x == 0 { "0".to_string() } else {
            let input_val = input.parse::<u64>().unwrap();
            let result = input_val * x;
            result.to_string()
        }
    }
}
// * `*[/A]*`: When pressed, divides the displayed value by `A`, rounded down.
fn div_x(x: u64) -> impl Fn(&str) -> String {
    move |input| {
        let input_val = input.parse::<u64>().unwrap();
        let result = input_val / x;
        result.to_string()
    }
}

// * `*[A->B]*`: When pressed, replaces all instances of `A` in the displayed value with `B`.
fn repalce_x_with_y(x: impl Into<String>, y: impl Into<String>) -> impl Fn(&str) -> String {
    let x = x.into();
    let y = y.into();
    move |input| {
        input.replace(&x, &y)
    }
}

// * `*[oct]*`: When pressed, replaces the displayed value with the digits of its octal representation.
fn oct(input: &str) -> String {
    let input_val = input.parse::<u64>().unwrap();
    let result = format!("{:o}", input_val);
    result
}

// * `*[bksp]*`: When pressed, removes the rightmost digit of the displayed value.
fn bksp(input: &str) -> String {
    if input.len() == 1 {
        "0".to_string()
    } else {
        input[0..input.len()-1].to_string()
    }
}

fn parse_button(button: &str) -> Box<dyn Fn(&str) -> String> {
    // start with the easiest ones
    if button == "[oct]" { return Box::new(oct) } // as for<'a> fn(&'a str) -> String }
    if button == "[bksp]" { return Box::new(bksp) }

    let append_re = regex!(r"\[(\d+)\]");
    if append_re.is_match(button) {
        let caps = append_re.captures(button).unwrap();
        let x_str = caps.get(1).unwrap().as_str();

        return Box::new(append_x(x_str.to_owned()));
    }

    let mult_re = regex!(r"\[\*(\d+)\]");
    if mult_re.is_match(button) {
        let caps = mult_re.captures(button).unwrap();
        let x_str = caps.get(1).unwrap().as_str();

        return Box::new(mult_x(x_str.parse::<u64>().unwrap()));
    }

    let div_re = regex!(r"\[\/(\d+)\]");
    if div_re.is_match(button) {
        let caps = div_re.captures(button).unwrap();
        let x_str = caps.get(1).unwrap().as_str();

        return Box::new(div_x(x_str.parse::<u64>().unwrap()));
    }

    let replace_re = regex!(r"\[(\d+)->(\d+)\]");
    if replace_re.is_match(button) {
        let caps = replace_re.captures(button).unwrap();
        let x_str = caps.get(1).unwrap().as_str();
        let y_str = caps.get(2).unwrap().as_str();

        return Box::new(repalce_x_with_y(x_str.to_owned(), y_str.to_owned()));
    }

    // did not match anything
    return Box::new(|x| { x.to_string() })
}

fn parse_buttons (input: &str) -> Vec<Box<dyn Fn(&str) -> String>> {
    let buttons = input.lines().flat_map(|line| {
        line.split(" ").map(parse_button)
    }).collect_vec();
    buttons
}

enum ButtonAgent {
    Append(u64, u64),
    Multiply(u64),
    Divide(u64),
    Replace(String, String),
    Oct,
    Backspace,
}

fn parse_button_agent(button: &str) -> Option<ButtonAgent> {
    let value = button.strip_prefix('[')?.strip_suffix(']')?;

    match value {
        "oct" => Some(ButtonAgent::Oct),
        "bksp" => Some(ButtonAgent::Backspace),
        _ if value.starts_with('*') => Some(ButtonAgent::Multiply(value[1..].parse().ok()?)),
        _ if value.starts_with('/') => Some(ButtonAgent::Divide(value[1..].parse().ok()?)),
        _ if value.contains("->") => {
            let (from, to) = value.split_once("->")?;
            Some(ButtonAgent::Replace(from.to_owned(), to.to_owned()))
        }
        _ => {
            let digits = value.parse::<u64>().ok()?;
            Some(ButtonAgent::Append(digits, 10u64.pow(value.len() as u32)))
        }
    }
}

fn apply_button_agent(button: &ButtonAgent, state: u64) -> u64 {
    match button {
        ButtonAgent::Append(value, place) => {
            if state == 0 { *value } else { state * place + value }
        }
        ButtonAgent::Multiply(value) => state * value,
        ButtonAgent::Divide(value) => state / value,
        ButtonAgent::Replace(from, to) => state
            .to_string()
            .replace(from, to)
            .parse::<u64>()
            .unwrap(),
        ButtonAgent::Oct => format!("{state:o}").parse::<u64>().unwrap(),
        ButtonAgent::Backspace => state / 10,
    }
}

fn part_one_agent(input: &str) -> Option<u64> {
    let buttons: Vec<_> = input
        .split_whitespace()
        .filter_map(parse_button_agent)
        .collect();
    let mut states = HashSet::from([0u64]);

    for _ in 0..3 {
        states = states
            .iter()
            .flat_map(|state| buttons.iter().map(move |button| apply_button_agent(button, *state)))
            .collect();
    }

    Some(states.into_iter().sum())
}

pub fn part_one(input: &str) -> Option<u64> {
    let buttons = parse_buttons(input);

    let starting_state = "0";
    let mut results: Vec<u64> = Vec::new();

    for first_button in &buttons {
        let state_after_first_button = first_button(starting_state);

        for second_button in &buttons {
            let state_after_second_button = second_button(&state_after_first_button);

            for third_button in &buttons {
                let state_after_third_button = third_button(&state_after_second_button);
                let state_value = state_after_third_button.parse::<u64>().unwrap();
                results.push(state_value);

            }
        }
    }

    Some(results.iter().unique().sum::<u64>())

}

pub fn part_two(_input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_helpers() {
        let append_1 = append_x("1");
        assert_eq!(append_1("2"), "21");
        assert_eq!(append_1("234"), "2341");
        assert_eq!(append_1("0"), "1");

        let append_23 = append_x("23");
        assert_eq!(append_23("123"), "12323");

        let mult_2 = mult_x(2);
        assert_eq!(mult_2("11"), "22");
        assert_eq!(mult_2("0"), "0");

        let mult_99 = mult_x(99);
        assert_eq!(mult_99("123"), "12177");

        let mult_0 = mult_x(0);
        assert_eq!(mult_0("99"), "0");

        let div_7 = div_x(7);
        assert_eq!(div_7("7"), "1");
        assert_eq!(div_7("2"), "0");
        assert_eq!(div_7("99"), "14");

        let replace_1_9 = repalce_x_with_y("1", "9");
        assert_eq!(replace_1_9("1234567891"), "9234567899");

        assert_eq!(oct("123"), "173");
        assert_eq!(oct("173"), "255");

        assert_eq!(bksp("26"), "2");
        assert_eq!(bksp("2"), "0");
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_one_agent() {
        assert_eq!(part_one_agent(&advent_of_code::template::read_file("examples", DAY)), Some(4268));
        assert_eq!(part_one_agent(&advent_of_code::template::read_file("inputs", DAY)), Some(19953));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
