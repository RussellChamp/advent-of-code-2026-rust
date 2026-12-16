use itertools::Itertools;
use std::fmt;

advent_of_code::solution!(9);

#[derive(Clone,Copy,Debug,PartialEq)]
enum Cell {
    Obstruction, // #
    Damaged, // .
    Vertical, // |
    Horizontal, // -
    CornerF, // F, Below&Right
    Corner7, // 7, Below&Left
    CornerL, // L, Above&Right
    CornerJ // J, Above&Left
}
impl fmt::Display for Cell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", match self {
            Cell::Obstruction => '#',
            Cell::Damaged => '.',
            Cell::Vertical => '|',
            Cell::Horizontal => '-',
            Cell::CornerF => 'F',
            Cell::Corner7 => '7',
            Cell::CornerL => 'L',
            Cell::CornerJ => 'J',
        })
    }
}

#[derive(Debug)]
struct Grid {
    cells: Vec<Cell>,
    width: usize,
    height: usize
}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "width: {}", self.width)?;
        writeln!(f, "height: {}", self.height)?;
        for row in self.cells.chunks(self.width) {
            let line: String = row.iter().map(ToString::to_string).collect();
            writeln!(f, "{line}")?;
        }
        write!(f, "Total items: {}", self.cells.len())
    }
}

fn parse_cell(c: char) -> Option<Cell> {
    match c {
        '#' => Some(Cell::Obstruction),
        '.' => Some(Cell::Damaged),
        '|' => Some(Cell::Vertical),
        '-' => Some(Cell::Horizontal),
        'F' => Some(Cell::CornerF),
        '7' => Some(Cell::Corner7),
        'L' => Some(Cell::CornerL),
        'J' => Some(Cell::CornerJ),
        _ => None
    }
}

fn parse_input(input: &str) -> Option<Grid> {
    let mut lines = input.lines().filter(|l| !l.is_empty()).peekable();
    let height = lines.clone().count();
    let width = lines.peek()?.chars().count();
    let cells = lines.flat_map(|line| line.chars().filter_map(parse_cell)).collect_vec();

    Some(Grid { cells, width, height })
}

// return the row where the cell is located (0 indexed)
fn get_row(cell_idx: usize, grid_width: usize) -> Option<usize> {
    Some(cell_idx / grid_width)
}

// return the column where the cell is located (0 indexed)
fn get_col(cell_idx: usize, grid_width: usize) -> Option<usize> {
    Some(cell_idx % grid_width)
}

fn get_component_cost(cell: Cell) -> usize {
    match cell {
        Cell::Obstruction => 0,
        Cell::Damaged => 0,
        Cell::Vertical => 2,
        Cell::Horizontal => 3,
        Cell::CornerF => 5,
        Cell::Corner7 => 7,
        Cell::CornerL => 11,
        Cell::CornerJ => 13
    }
}

fn price_cell(cell: Cell, cell_idx: usize, grid_width: usize) -> Option<usize> {
    let component_cost = get_component_cost(cell);
    let row = get_row(cell_idx, grid_width).expect("Invalid row!");
    let col = get_col(cell_idx, grid_width).expect("Invalid col!");
    let position_factor = (1 + row) + 1000 * col;
    Some(component_cost * position_factor)
}

fn price_grid(grid: &Grid) -> Option<usize> {
    let prices = grid.cells.iter().enumerate().filter_map(|(cell_idx, &cell)| price_cell(cell, cell_idx, grid.width));
    Some(prices.sum())
}

// boundry checks should be performed inline so that we don't have to change types to isize
fn get_cell_idx(row: usize, col: usize, grid_width: usize) -> usize {
    row * grid_width + col
}


fn get_cell_replacement(up: Option<&Cell>, down: Option<&Cell>, left: Option<&Cell>, right: Option<&Cell>) -> Option<Cell> {
    // we will assume that the grid is not invalid
    // BLOCKER-BASED CHECKS
    let up_is_blocked = up.is_none() || up == Some(&Cell::Obstruction) || up == Some(&Cell::Horizontal) || up == Some(&Cell::CornerJ) || up == Some(&Cell::CornerL);
    let down_is_blocked = down.is_none() || down == Some(&Cell::Obstruction) || down == Some(&Cell::Horizontal) || down == Some(&Cell::Corner7) || down == Some(&Cell::CornerF);
    let left_is_blocked = left.is_none() || left == Some(&Cell::Obstruction) || left == Some(&Cell::Vertical) || left == Some(&Cell::Corner7) || left == Some(&Cell::CornerJ);
    let right_is_blocked = right.is_none() || right == Some(&Cell::Obstruction) || right == Some(&Cell::Vertical) || right == Some(&Cell::CornerF) || right == Some(&Cell::CornerL);

    // TOP CORNERS
    // TOP LEFT (F)
    if up_is_blocked && left_is_blocked { return Some(Cell::CornerF); }
    // TOP RIGHT (7)
    if up_is_blocked && right_is_blocked { return Some(Cell::Corner7); }

    // BOTTOM CORNERS
    // BOTTOM LEFT (L)
    if down_is_blocked && left_is_blocked { return Some(Cell::CornerL); }
    // BOTTOM RIGHT
    if down_is_blocked && right_is_blocked { return Some(Cell::CornerJ); }

    // FLAT LINES
    // HORIZONTAL (-)
    if up_is_blocked && down_is_blocked { return Some(Cell::Horizontal); }
    // VERTICAL (|)
    if left_is_blocked && right_is_blocked { return Some(Cell::Vertical); }

    // REQUIREMENT CHECKS BECAUSE SOMETHING'S THERE
    let up_has_incoming = up == Some(&Cell::Vertical) || up == Some(&Cell::Corner7) || up == Some(&Cell::CornerF);
    let down_has_incoming = down == Some(&Cell::Vertical) || down == Some(&Cell::CornerJ) || down == Some(&Cell::CornerL);
    let left_has_incoming = left == Some(&Cell::Horizontal) || left == Some(&Cell::CornerF) || left == Some(&Cell::CornerL);
    let right_has_incoming = right == Some(&Cell::Horizontal) || right == Some(&Cell::Corner7) || right == Some(&Cell::CornerJ);

    // INCOMING TOP CONNECTION
    if up_has_incoming && down_has_incoming { return Some(Cell::Vertical); }
    if left_has_incoming && right_has_incoming { return Some(Cell::Horizontal); }

    if up_has_incoming && left_has_incoming { return Some(Cell::CornerJ); }
    if up_has_incoming && right_has_incoming { return Some(Cell::CornerL); }

    if down_has_incoming && left_has_incoming { return Some(Cell::Corner7); }
    if down_has_incoming && right_has_incoming { return Some(Cell::CornerF); }

    None
}

fn deduce_grid_parts(grid: &mut Grid) {
    let mut found_something: bool;

    'outer: loop {
        // println!("Looping through all elements in grid!");
        found_something = false;
        for row in 0..grid.height {
            for col in 0..grid.width {
                let cell_idx = get_cell_idx(row, col, grid.width);
                let cell = grid.cells[cell_idx];

                // only work on damaged cells
                if cell != Cell::Damaged { continue }

                // determine if we can replace this cell - if two sides are available, we can deduce the grid part
                let up = if row == 0 { None } else { grid.cells.get(get_cell_idx(row-1, col, grid.width)) };
                let down = if row == grid.height - 1 { None } else { grid.cells.get(get_cell_idx(row+1,col,grid.width)) };
                let left = if col == 0 { None } else { grid.cells.get(get_cell_idx(row,col-1,grid.width)) };
                let right = if col == grid.width - 1 { None } else { grid.cells.get(get_cell_idx(row,col+1,grid.width)) };

                let cell_replacement = get_cell_replacement(up, down, left, right);

                if cell_replacement.is_some() {
                    grid.cells[cell_idx] = cell_replacement.unwrap();
                    found_something = true;
                    // println!("Replaced damaged component at ({},{}) with {:?}", row, col, cell_replacement);
                }

            }
        }
        if !found_something { break 'outer }
    }
    // iterated through all items without finding one we could deduce
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut grid = parse_input(input).expect("Failed to parse grid");

    // println!("Parsed grid of size {}x{}", grid.width, grid.height);

    deduce_grid_parts(&mut grid);

    // println!("{:#}", grid);

    let price = price_grid(&grid).expect("Failed to price Grid!");
    // println!("Price of grid is {}", price);

    Some(price as u64)
}

pub fn part_two(_input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one_1() {
        let result = part_one(&&advent_of_code::template::read_file_part("examples", DAY, 11));
        assert_eq!(result, Some(290521));
    }

    #[test]
    fn test_part_one_2() {
        let result = part_one(&&advent_of_code::template::read_file_part("examples", DAY, 12));
        assert_eq!(result, Some(50104));
    }

    #[test]
    fn test_part_one_3() {
        let result = part_one(&&advent_of_code::template::read_file_part("examples", DAY, 13));
        assert_eq!(result, Some(1853455));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
