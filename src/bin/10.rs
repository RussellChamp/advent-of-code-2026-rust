use itertools::Itertools;
use std::fmt;

advent_of_code::solution!(10);

#[derive(Clone,Copy,Debug,PartialEq)]
enum Cell {
    Path,
    Crystal,
    Robot,
    Shelter
}
fn parse_cell(c: char) -> Option<Cell> {
    match c {
        '.' => Some(Cell::Path),
        '#' => Some(Cell::Crystal),
        '@' => Some(Cell::Robot),
        'S' => Some(Cell::Shelter),
        _ => None
    }
}
impl fmt::Display for Cell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", match self {
            Cell::Path => '.',
            Cell::Crystal => '#',
            Cell::Robot => 'R',
            Cell::Shelter => 'S'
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
        writeln!(f, "width: {}, height: {}", self.width, self.height)?;
        for row in self.cells.chunks(self.width) {
            let line: String = row.iter().map(ToString::to_string).collect();
            writeln!(f, "{line}")?;
        }
        write!(f, "Total items: {}", self.cells.len())
    }
}

fn parse_input(input: &str) -> Option<Vec<Grid>> {
    let mut grids = Vec::new();
    // separate grids are split by blank lines
        let grid_chunks = input.lines().chunk_by(|line| !line.is_empty());
        for (has_lines, grid_lines) in grid_chunks.into_iter() {
            if !has_lines { continue; }

            if let Some(grid) = parse_grid_lines(grid_lines) {
                grids.push(grid);
            }
        }

    Some(grids)
}

fn parse_grid_lines<'a>(lines: impl Iterator<Item = &'a str>) -> Option<Grid> {
    let lines = lines.collect_vec();
    let height = lines.len();
    let width = lines.first()?.chars().count();
    let cells = lines.iter().flat_map(|line| line.chars().filter_map(parse_cell)).collect_vec();

    Some(Grid { cells, width, height })
}

fn get_robot_positions(grid: &Grid) -> Vec<usize> {
    grid.cells.iter().enumerate().filter_map(|(idx, &cell)| if cell.eq(&Cell::Robot) { Some(idx) } else { None }).collect_vec()
}
fn get_shelter_positions(grid: &Grid) -> Vec<usize> {
    grid.cells.iter().enumerate().filter_map(|(idx, &cell)| if cell.eq(&Cell::Shelter) { Some(idx) } else { None }).collect_vec()
}

fn get_cell_neighbors(idx: usize, grid_width: usize, grid_height: usize) -> [Option<usize>; 4] {
    let left = if idx % grid_width == 0 { None } else { Some(idx - 1) };
    let right = if idx % grid_width == grid_width - 1 { None } else { Some(idx + 1) };
    let up = if idx / grid_width == 0 { None } else { Some(idx - grid_width) };
    let down = if idx / grid_width >= grid_height - 1 { None } else { Some(idx + grid_width) };

    [left, right, up, down]
}

pub fn part_one(input: &str) -> Option<u64> {
    let grids = parse_input(input);

    let grid_totals = grids.unwrap().into_iter().map(|grid| {
        // Once we've parsed all the grids, let's calculate the robot positions
        // println!("\n{:#}", grid);
        let grid_size = grid.cells.len();

        // Use BFS algorithm
        // attempt to guide each robot to a shelter in the fewest possible steps
        // this might be the wrong approach but for now we'll cheat and attempt to pair up the n-th robot with the n-th shelter
        let robot_actions = get_robot_positions(&grid).into_iter().zip(get_shelter_positions(&grid)).map(
            |(robot_position, shelter_position)| {
            // println!("Robot@{} seeking shelter@{}", robot_position, shelter_position);
            let mut grid_queue = Vec::new();
            grid_queue.push(robot_position);

            let mut grid_distances = vec![None; grid_size];
            grid_distances[robot_position] = Some(0);

            while grid_queue.len() > 0 {
                let current_cell_idx = grid_queue.pop().expect("No cell in queue!");
                for &neighbor_idx in get_cell_neighbors(current_cell_idx, grid.width, grid.height).iter().flatten() {
                    if grid.cells[neighbor_idx] != Cell::Crystal && grid_distances[neighbor_idx] == None {
                        grid_distances[neighbor_idx] = Some(grid_distances[current_cell_idx].unwrap() + 1);
                        grid_queue.push(neighbor_idx);
                    }
                    // quit the loop early after we calculate the shelter cost
                    if neighbor_idx == shelter_position { break }
                }
            }
            // let result = grid_distances[shelter_position].unwrap();
            // println!("Took {} commands!", result);
            grid_distances[shelter_position]
        });

        let total: usize = robot_actions.flatten().sum::<usize>();
        // println!("All robots in zone took {} steps", total);
        total
    });

    let grid_totals = grid_totals.collect_vec();
    // println!("Total actions: {:?}", grid_totals);

    let grid_product = grid_totals.iter().product::<usize>();
    // println!("Grid product: {}", grid_product);
    Some(grid_product as u64)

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
        let action_count = 28 * 36 * 48;
        assert_eq!(result, Some(action_count));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
