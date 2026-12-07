use itertools::Itertools;

advent_of_code::solution!(3);

#[derive(Copy, Clone, PartialEq)]
enum Cell {
    Ground = 0,
    Tree = 1,
}

fn parse_cell(c: char) -> Option<Cell> {
    match c {
        '.' => Some(Cell::Ground),
        '#' => Some(Cell::Tree),
        _ => None,
    }
}

fn convert_to_index(row: usize, col: usize, width: usize, height: usize) -> Option<usize> {
    if row >= height || col >= width {
        None
    } else {
        Some((row * width) + col)
    }
}

fn get_rotations(
    cur_row: usize,
    cur_col: usize,
    map_width: usize,
    map_height: usize,
    length: usize,
    r: usize,
) -> Option<(usize, usize, usize)> {
    // the position of the 3 other rotated vertices is calculated as follows.
    // if any rotaions result in invalid vertices, reject the whole thing
    let is_valid = cur_col + length >= r  // idx_b is valid
        && cur_row + length < map_height && cur_col + length >= 2 * r // idx_c is valid
        && cur_row + length >= r && cur_col  >= r; // idx_d is valid

    if is_valid {
        // (cur_row, cur_col+length) then move r down and left
        let idx_b = convert_to_index(cur_row + r, cur_col + length - r, map_width, map_height)?;
        // (cur_row+length, cur_col+length) then move left twice r
        let idx_c = convert_to_index(
            cur_row + length,
            cur_col + length - 2 * r,
            map_width,
            map_height,
        )?;
        // (cur_row+length, cur_col) then move r down and left
        let idx_d = convert_to_index(cur_row + length - r, cur_col - r, map_width, map_height)?;

        Some((idx_b, idx_c, idx_d))
    } else {
        None
    }
}

fn count_squares(input: &str, count_rotations: bool) -> Option<u64> {
    // take the input and find the width and height of the map
    // height: the number of lines (minus the empty line)
    let map_height = input.lines().count();
    // width: the number of characters in the first line (minus the linebreak)
    let map_width = input.lines().next()?.chars().count();
    // convert the entire map into a single vector for easier indexing
    let cells = input
        .lines()
        .flat_map(|line| line.chars().filter_map(parse_cell))
        .collect_vec();
    // attempt to locate all "squares" in the map
    // * start in the top-left corner of the map (0,0) and index 0
    let mut count = 0;
    for cur_row in 0..(map_height - 1) {
        // do not iterate the final row because squares must be a 2x2 size minimum
        for cur_col in 0..(map_width - 1) {
            // do not iterate the final column because squares must be a 2x2 size minimum
            // if the cell is an empty space, we can eject early
            if cells[convert_to_index(cur_row, cur_col, map_width, map_height)?] != Cell::Tree {
                continue;
            }

            // while we expect maps to typically be square, we won't make assumptions
            // if we are counting rotations the max size will be greater. we'll just call it the max height/width for now and put guards in so we don't go out of bounds
            let max_square_side = if count_rotations {
                (map_width - 1).max(map_height - 1)
            } else {
                (map_width - cur_col - 1).min(map_height - cur_row - 1)
            };
            for length in 1..=max_square_side {
                let is_valid = cur_row + length < map_height && cur_col + length < map_width;
                if is_valid
                    && cells[convert_to_index(cur_row, cur_col + length, map_width, map_height)?]
                        == Cell::Tree
                    && cells[convert_to_index(cur_row + length, cur_col, map_width, map_height)?]
                        == Cell::Tree
                    && cells[convert_to_index(
                        cur_row + length,
                        cur_col + length,
                        map_width,
                        map_height,
                    )?] == Cell::Tree
                {
                    count += 1;
                }

                if count_rotations && length > 1 && max_square_side > 1 {
                    let max_rotations = (length - 1).min(max_square_side - 1);
                    for r in 1..=max_rotations {
                        // the position of the 3 other rotated vertices is calculated as follows.
                        // if any rotaions result in invalid vertices, reject the whole thing
                        let rotations =
                            get_rotations(cur_row, cur_col, map_width, map_height, length, r);
                        if rotations.is_none() {
                            continue;
                        }
                        let (idx_b, idx_c, idx_d) = rotations?;
                        if cells[idx_b] == Cell::Tree
                            && cells[idx_c] == Cell::Tree
                            && cells[idx_d] == Cell::Tree
                        {
                            count += 1;
                        }
                    }
                }
            }
        }
    }
    Some(count)
}

// A solution devised by an AI agent
// This solution was slower for part1 but about 2.7x faster for part2
#[allow(dead_code)]
#[allow(clippy::needless_range_loop)]
fn count_squares_agent(input: &str, count_rotations: bool) -> Option<u64> {
    let lines: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    let height = lines.len();
    let width = lines.first()?.len();

    if height < 2 || width < 2 {
        return Some(0);
    }

    let mut trees = vec![false; width * height];
    for (row, line) in lines.iter().enumerate() {
        if line.len() != width {
            return None;
        }

        for (col, cell) in line.iter().enumerate() {
            trees[row * width + col] = *cell == b'#';
        }
    }

    let mut count = 0;
    let max_length = if count_rotations {
        width.max(height) - 1
    } else {
        width.min(height) - 1
    };

    for row in 0..height - 1 {
        for col in 0..width - 1 {
            if !trees[row * width + col] {
                continue;
            }

            for length in 1..=max_length {
                let bottom = row + length;
                let right = col + length;

                if bottom < height
                    && right < width
                    && trees[row * width + right]
                    && trees[bottom * width + col]
                    && trees[bottom * width + right]
                {
                    count += 1;
                }

                if !count_rotations || length < 2 {
                    continue;
                }

                for rotation in 1..length {
                    if col < rotation || bottom >= height {
                        continue;
                    }

                    let b_col = col + length - rotation;
                    let c_col = col + length - 2 * rotation;
                    let d_row = bottom - rotation;
                    let d_col = col - rotation;

                    if b_col < width
                        && c_col < width
                        && trees[(row + rotation) * width + b_col]
                        && trees[bottom * width + c_col]
                        && trees[d_row * width + d_col]
                    {
                        count += 1;
                    }
                }
            }
        }
    }

    Some(count)
}

pub fn part_one(input: &str) -> Option<u64> {
    count_squares(input, false)
}

pub fn part_two(input: &str) -> Option<u64> {
    // count valid squares but also support rotations
    // we only need to check rotations up to 90deg (non-inclusive) because a 90deg rotates square is identical to the original
    //
    // once we have a point under consideration, we can determine the vertices of possible other rotated squares as follows
    // * 0deg check: perform the check as usual
    // * next check (clockwise rotation):
    //   increase the row position by 1 and reduce the column position by one (moving the point 1 unit down-left) for the other check vertices
    //   check that all calculated vertices are valid (non-negative)
    // Eg (Let 'S' represent the starting vertex)
    // A 2x2 square has a side length of 1 and cannot be rotated
    // S#   ==> ? ==>   #S
    // ##               ##
    // A 3x3 square has a side length of 2 and can be rotated *1* way
    // S.#      .S.
    // ...  ==> #.#
    // #.#      .#.
    // A 4x4 square has a side length of 3 and can be roated *2* ways
    // S..#         .S...       ..S.
    // ....   ==>   ...#   ==>  #...    ==> (Any further and we would achieve a 90deg rotation)
    // ....         #...        ...#
    // #..#         ..#.        .#..
    // A 5x5 square has a side length of 4 and can be rotated *3* ways
    // S...#        .S...       ..S..       ...S.
    // .....        ....#       .....       #....
    // .....  ==>   .....  ==>  #...#  ==>  .....
    // .....        #....       .....       ....#
    // #...#        ...#.       ..#..       .#...
    // R0@(0,0): (0,0), (0,4), (4,4), (4,0)
    // R1@(0,0): (0,0), (1,3), (4,2), (3,-1);  R1@(0,1): (0,1), (1,4), (4,3), (3,0)
    // R2@(0,0): (0,0), (2,0), (4,0), (2,-2);  R2@(0,2): (0,2), (2,4), (4,2), (2,0)
    // R3@(0,0): (0,0), (3,1), (4,-2), (1,-3); R3@(0,3): (0,3), (3,4), (4,1), (1,0);
    // the pattern follows that there are (length - 1) ways to rotate a square on a grid
    // we can iterate through each rotation option 'r' 0..length and calculate the 4 vertices (clockwise)
    // #1: (cur_row, cur_col)
    // #2: (cur_row + r, cur_col + length - r) [down-left]
    // #3: (cur_row + length, cur_col + length - 2 * r) [left-left]
    // #4: (cur_row + length - r, cur_col - r) [up-left]
    // Eg
    // Calculating the rotational vertices for the a 5x5 square starting at the origin (0,0) gets us the following
    // Start: (0,0); Side Length: 4; Rotation: 0
    //  {(0,0), (0+0, 0+4-0), (0+4, 0-0), (0+4-0, 0+4-0)} => {(0,0), (0,4), (4,0), (4,4)} This is our original square
    //
    // Start: (0,0); Side Length: 4; Rotation: 1
    // {(0,0), (0+1, 0+4-1), (0+4, 0+4-2), (0+4-1, 0-1)} => {(0,0), (1,3), (4,2), (3,-1)} This contains an invalid vertex and would be rejected
    //
    // Start: (0,0); Side Length: 4; Rotation: 2
    // {(0,0), (0+2, 0+4-2), (0+4, 0+4-4), (0+4-2, 0-2)} => {(0,0), (2,2), (4,0), (2,-2)} This contains an invalid vertex and would be rejected
    //
    // Consider instead starting at vertex (0, 2), which would result in the following rotations
    // Start: (0,2); Side Length: 4; Rotation: 0 => (trivial)
    // Start: (0,2); Side Length: 4; Rotation: 1 => {(0,2), (1,5), (4,4), (3,1)} // contains a vertex outside the map
    // Start: (0,2); Side Length: 4; Rotation: 2 => {(0,2), (2,4), (4,2), (2,0)} // within the map and can be checked for trees

    count_squares(input, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_rotations() {
        // for a 5x5 grid, get the diamond rotations when we're starting at (0,2)
        let (cur_row, cur_col, map_width, map_height, length, r) = (0, 2, 5, 5, 4, 2);
        let result = get_rotations(cur_row, cur_col, map_width, map_height, length, r);
        assert_eq!(result, Some((14, 22, 10)))
    }

    #[test]
    fn test_agent_matches_original() {
        for example in 1..=6 {
            let input = advent_of_code::template::read_file_part("examples", DAY, example);
            assert_eq!(count_squares_agent(&input, false), count_squares(&input, false));
        }

        for example in 21..=28 {
            let input = advent_of_code::template::read_file_part("examples", DAY, example);
            assert_eq!(count_squares_agent(&input, true), count_squares(&input, true));
        }
    }

    #[test]
    fn test_part_one_1() {
        assert_eq!(
            part_one(&advent_of_code::template::read_file_part(
                "examples", DAY, 1
            )),
            Some(2)
        );
    }
    #[test]
    fn test_part_one_2() {
        assert_eq!(
            part_one(&advent_of_code::template::read_file_part(
                "examples", DAY, 2
            )),
            Some(2)
        );
    }
    #[test]
    fn test_part_one_3() {
        assert_eq!(
            part_one(&advent_of_code::template::read_file_part(
                "examples", DAY, 3
            )),
            Some(2)
        );
    }
    #[test]
    fn test_part_one_4() {
        assert_eq!(
            part_one(&advent_of_code::template::read_file_part(
                "examples", DAY, 4
            )),
            Some(2)
        );
    }
    #[test]
    fn test_part_one_5() {
        assert_eq!(
            part_one(&advent_of_code::template::read_file_part(
                "examples", DAY, 5
            )),
            Some(5)
        );
    }
    #[test]
    fn test_part_one_6() {
        assert_eq!(
            part_one(&advent_of_code::template::read_file_part(
                "examples", DAY, 6
            )),
            Some(30)
        );
    }

    #[test]
    fn test_part_two_1() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 21,
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two_2() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 22,
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two_3() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 23,
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two_4() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 24,
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two_5() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 25,
        ));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two_6() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 26,
        ));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two_7() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 27,
        ));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_two_8() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 28,
        ));
        assert_eq!(result, Some(196));
    }
}
