use itertools::Itertools;

advent_of_code::solution!(4);

#[derive(PartialEq, PartialOrd, Clone, Copy)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
    Unknown = 6
}
fn next(color: Color) -> Option<Color> {
    match color {
        Color::Red => Some(Color::Orange),
        Color::Orange => Some(Color::Yellow),
        Color::Yellow => Some(Color::Green),
        Color::Green => Some(Color::Blue),
        Color::Blue => Some(Color::Violet),
        Color::Violet => Some(Color::Unknown),
        Color::Unknown => Some(Color::Red)
    }
}

fn parse_barcode(line: &str) -> Vec<Color> {
    line.chars().filter_map(parse_color).collect_vec()
}

fn parse_color(c: char) -> Option<Color> {
        match c {
        'r' => Some(Color::Red),
        'o' => Some(Color::Orange),
        'y' => Some(Color::Yellow),
        'g' => Some(Color::Green),
        'b' => Some(Color::Blue),
        'v' => Some(Color::Violet),
        '?' => Some(Color::Unknown),
        _ => None,
    }
}

// this should only be called with non-unkown barcode vecs
// fn get_lowest_count(barcode: Vec<Color>) -> Option<u64> {
//     let barcode_size = barcode.iter().count();
//     // check whether the first two instructions can be repeated infinetely, then check 3, then 4, etc, up to size-1
//     'outer: for instruction_count in 2..barcode_size {
//         // check each color in the barcode agains the repeating portion
//         for idx in 0..barcode_size {
//             if barcode[idx] != barcode[idx % instruction_count] {
//                 continue 'outer;
//             }
//         }
//         // if we get through this loop without breaking, we found a match!
//         return Some(instruction_count as u64);
//     }
//     // if we cycled through all options up until size-1 then we MUST use the full barcode instructions
//     Some(barcode_size as u64)
// }
// fn get_instructions(barcode: Vec<Color>) -> Option<u64> {
//     let barcode_length = barcode.len();
//     // let's take care of some easy cases:
//     // if all characters are equal
//     if barcode.iter().all_equal() {
//         return Some(1);
//     }
//     // if all characters are ? except for one
//     let unknown_count = barcode.iter().filter(|c| **c == Color::Unknown).count();
//     if unknown_count == barcode_length - 1 {
//         return Some(1);
//     }
//     if unknown_count == 0 {
//         return get_lowest_count(barcode);
//     } else {
//         // create new barcodes where we replace the ? with random other colors
//         // until we find the lowest possible number of instructions
//         let cur_lowest = barcode_length;
//         //
//         return Some(barcode_length as u64);
//     }
// }

#[allow(dead_code)]
fn dynamic_count(barcode: Vec<Color>) -> Option<u64> {
    let barcode_size = barcode.len();
    // find all the positions where "Unknowns" are originally
    let unknowns = barcode.iter().positions(|c| *c == Color::Unknown).collect_vec();

    // start by checking if only 1 instruction will satisfy the entire barcode, then 2, then 3, etc up to size -1
    // we are going to do some manual range management
    'outer: for instruction_count in 1..barcode_size {
        let mut barcode_clone = barcode.to_vec();
        let mut barcode_idx = 0;
        'barcode_idx_loop: while barcode_idx < barcode_size {
            // if we find an "unknown" barcode, assign it to "Red" and hope for the best
            if barcode_clone[barcode_idx] == Color::Unknown {
                barcode_clone[barcode_idx] = Color::Red;
            }

            // compare each barcode character to the repeating portion
            if barcode_clone[barcode_idx] != barcode_clone[barcode_idx % instruction_count] {
                // if this color *doesn't* match *but* the current color used to be an "unknown"
                // just set it to what we expect to see if what we expect is a "later" color
                if unknowns.is_empty() {
                    continue 'outer;
                } else if unknowns.contains(&barcode_idx) && barcode_clone[barcode_idx % instruction_count] > barcode_clone[barcode_idx] {
                    barcode_clone[barcode_idx] = barcode_clone[barcode_idx % instruction_count];
                } else {
                    // if it didn't used to be an "unknown" then "unwind" back to the last known "unknown" position
                    // and increment that "unknown" by another Color position up.
                    // if that "unknown" is already at the last option Violet then reset this "Unknown" and unwind to the previous one
                    'unwind: loop {
                        let prev_unknown_idx = unknowns.iter().filter(|&&idx| idx <= barcode_idx).max()?;
                        // if we get all the way back to the first "Unknown" and it is Violet then we must give up
                        if prev_unknown_idx == unknowns.first()? && barcode_clone[*prev_unknown_idx] == Color::Violet {
                            // this attempt is hosed! try again with a higher instruction_count
                            continue 'outer;
                        } else {
                            if barcode_clone[*prev_unknown_idx] == Color::Violet {
                                // if we hit an unknown that's gone all the way up to Violet, then reset it and loop again to find the next-previous Unknown
                                barcode_clone[*prev_unknown_idx] = Color::Unknown;
                                barcode_idx = *unknowns.iter().filter(|&&idx| idx < *prev_unknown_idx).max()?;
                                continue 'unwind;
                            } else {
                                let next_color = next(barcode_clone[*prev_unknown_idx]);
                                barcode_clone[*prev_unknown_idx] = next_color?;
                                barcode_idx = *prev_unknown_idx;
                                continue 'barcode_idx_loop;
                            }
                        }
                    }
                }
            }
            // if we get to this point and we've run out of barcode colors we've found a match!
            if barcode_idx == barcode_size - 1 {
                return Some(instruction_count as u64);
            } else {
                barcode_idx += 1;
                // and continue the barcode_idx_loop
            }
        }
    }

    // if we checked all shorter options and they didn't work, we have to use the full barcode length as instructions
    Some(barcode_size as u64)
}

fn dynamic_count_agent(barcode: &[Color]) -> Option<u64> {
    let barcode_size = barcode.len();

    for instruction_count in 1..=barcode_size {
        let is_valid = (0..instruction_count).all(|offset| {
            let mut known_color = None;

            for index in (offset..barcode_size).step_by(instruction_count) {
                let color = barcode[index];
                if color == Color::Unknown {
                    continue;
                }

                if let Some(previous) = known_color {
                    if previous != color {
                        return false;
                    }
                } else {
                    known_color = Some(color);
                }
            }

            true
        });

        if is_valid {
            return Some(instruction_count as u64);
        }
    }

    Some(barcode_size as u64)
}

pub fn part_one(input: &str) -> Option<u64> {
    let result = input.lines().fold(0u64, |total, line| {
        let instructions = dynamic_count_agent(&parse_barcode(line));

        if instructions.is_some() { total + instructions.unwrap() } else { total }
    });

    Some(result)
}

pub fn part_two(_input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dynamic_count() {
        assert_eq!(dynamic_count(parse_barcode("rgbrgbrgbr")), Some(3), "rgbrgbrgbr"); // rgbrgbrgbr
        assert_eq!(dynamic_count(parse_barcode("?rv")), Some(2), "?rv"); // vrv
        assert_eq!(dynamic_count(parse_barcode("o??v???y")), Some(5), "o??v???y"); // ovyvo
        assert_eq!(dynamic_count(parse_barcode("??bg?v??")), Some(4), "??bg?v??"); // bvbg
        assert_eq!(dynamic_count(parse_barcode("??b?????")), Some(1), "??b?????"); // b
        assert_eq!(dynamic_count(parse_barcode("???")), Some(1), "???"); // <ANY>
    }

    #[test]
    fn test_dynamic_count_agent() {
        assert_eq!(dynamic_count_agent(&parse_barcode("rgbrgbrgbr")), Some(3));
        assert_eq!(dynamic_count_agent(&parse_barcode("?rv")), Some(2));
        assert_eq!(dynamic_count_agent(&parse_barcode("o??v???y")), Some(5));
        assert_eq!(dynamic_count_agent(&parse_barcode("??bg?v??")), Some(4));
        assert_eq!(dynamic_count_agent(&parse_barcode("??b?????")), Some(1));
        assert_eq!(dynamic_count_agent(&parse_barcode("???")), Some(1));
        assert_eq!(dynamic_count_agent(&parse_barcode("r?ro")), Some(2));
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
