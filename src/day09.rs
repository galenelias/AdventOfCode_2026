use crate::itertools::Itertools;
use std::collections::HashSet;

#[derive(Eq, PartialEq, Hash, Debug, Copy, Clone)]
enum Direction {
	Up,
	Right,
	Down,
	Left,
}

fn does_trace_connect(trace: &char, dir: Direction, allow_dot: bool) -> bool {
	if allow_dot && trace == &'.' {
		return true;
	}
	match dir {
		Direction::Up => match trace {
			'|' | 'L' | 'J' => true,
			_ => false,
		},
		Direction::Right => match trace {
			'-' | 'L' | 'F' => true,
			_ => false,
		},
		Direction::Down => match trace {
			'|' | 'F' | '7' => true,
			_ => false,
		},
		Direction::Left => match trace {
			'-' | 'J' | '7' => true,
			_ => false,
		},
	}
}

fn get_trace_connections(
	r: usize,
	c: usize,
	grid: &Vec<Vec<char>>,
	allow_dot: bool,
) -> Vec<Direction> {
	let mut result = Vec::new();

	if r > 0 && does_trace_connect(&grid[r - 1][c], Direction::Down, allow_dot) {
		result.push(Direction::Up);
	}
	if r < grid.len() - 1 && does_trace_connect(&grid[r + 1][c], Direction::Up, allow_dot) {
		result.push(Direction::Down);
	}
	if c > 0 && does_trace_connect(&grid[r][c - 1], Direction::Right, allow_dot) {
		result.push(Direction::Left);
	}
	if c < grid[r].len() - 1 && does_trace_connect(&grid[r][c + 1], Direction::Left, allow_dot) {
		result.push(Direction::Right);
	}

	return result;
}

fn can_place(trace: char, c: &Vec<Direction>) -> bool {
	match trace {
		'|' => c.contains(&Direction::Up) && c.contains(&Direction::Down),
		'-' => c.contains(&Direction::Left) && c.contains(&Direction::Right),
		'F' => c.contains(&Direction::Down) && c.contains(&Direction::Right),
		'7' => c.contains(&Direction::Down) && c.contains(&Direction::Left),
		'L' => c.contains(&Direction::Up) && c.contains(&Direction::Right),
		'J' => c.contains(&Direction::Up) && c.contains(&Direction::Left),
		_ => unreachable!(),
	}
}

fn try_place_trace(r: usize, c: usize, grid: &Vec<Vec<char>>) -> Option<char> {
	for allow_dot in [false, true] {
		let connections = get_trace_connections(r, c, grid, allow_dot);

		if connections.len() == 2 {
			for trace in ['|', '-', '7', 'F', 'J', 'L'] {
				if can_place(trace, &connections) {
					return Some(trace);
				}
			}

			unreachable!();
		}
	}
	None
}

fn print_time(trace: &char) -> usize {
	match trace {
		'|' => 2,
		'-' => 3,
		'F' => 5,
		'7' => 7,
		'L' => 11,
		'J' => 13,
		'.' | '#' => 0,
		_ => unreachable!(),
	}
}

fn fill_unambiguous(grid: &mut Vec<Vec<char>>) -> bool {
	let mut did_write = false;

	for r in 0..grid.len() {
		for c in 0..grid[r].len() {
			if grid[r][c] == '.'
				&& let Some(trace) = try_place_trace(r, c, &grid)
			{
				grid[r][c] = trace;
				did_write = true;
			}
		}
	}

	return did_write;
}

fn print_grid(grid: &Vec<Vec<char>>) {
	for (r, row) in grid.iter().enumerate() {
		print!("{:3}: ", r);

		for ch in row {
			print!(
				"{}",
				match ch {
					'-' => '─',
					'|' => '│',
					'7' => '┐',
					'F' => '┌',
					'J' => '┘',
					'L' => '└',
					_ => *ch,
				}
			)
		}
		println!("");
	}
}

fn is_grid_valid(grid: &Vec<Vec<char>>, allow_dots: bool) -> bool {
	for r in 0..grid.len() {
		for c in 0..grid[r].len() {
			let connections = get_trace_connections(r, c, grid, allow_dots);
			if grid[r][c] != '#' && grid[r][c] != '.' && !can_place(grid[r][c], &connections) {
				return false;
			}
		}
	}
	true
}

fn walk_loop(grid: &Vec<Vec<char>>, mut r: usize, mut c: usize) -> Option<usize> {
	let ch = grid[r][c];
	let mut dir = if c < grid[0].len() - 1
		&& does_trace_connect(&ch, Direction::Right, false /*allow_dot*/)
	{
		Direction::Right
	} else if r < grid.len() - 1
		&& does_trace_connect(&ch, Direction::Down, false /*allow_dot*/)
	{
		Direction::Down
	} else if c > 0 && does_trace_connect(&ch, Direction::Left, false /*allow_dot*/) {
		Direction::Left
	} else {
		unreachable!("Can't walk loop");
	};

	let mut visited = HashSet::new();
	while visited.insert((r, c)) {
		(r, c) = match dir {
			Direction::Right => (r, c + 1),
			Direction::Down => (r + 1, c),
			Direction::Left => (r, c - 1),
			Direction::Up => (r - 1, c),
		};
		let ch = grid[r][c];

		if ch == '.' {
			return None; // Walked into unfinished
		}

		dir = match (ch, dir) {
			('-', _) => dir,
			('|', _) => dir,
			('F', Direction::Up) => Direction::Right,
			('F', Direction::Left) => Direction::Down,
			('7', Direction::Right) => Direction::Down,
			('7', Direction::Up) => Direction::Left,
			('L', Direction::Down) => Direction::Right,
			('L', Direction::Left) => Direction::Up,
			('J', Direction::Down) => Direction::Left,
			('J', Direction::Right) => Direction::Up,
			_ => unreachable!(),
		};
	}

	return Some(visited.len());
}

fn is_solved(grid: &Vec<Vec<char>>) -> bool {
	let r = 0;
	let c = grid[r]
		.iter()
		.enumerate()
		.filter(|(_, ch)| print_time(ch) != 0)
		.map(|(i, _)| i)
		.next()
		.unwrap();

	let loop_len = walk_loop(grid, r, c).unwrap();
	let total_nodes = grid
		.iter()
		.map(|row| row.iter().filter(|ch| *ch != &'#').count())
		.sum::<usize>();

	return loop_len == total_nodes;
}

fn sub_solve(
	grid: &mut Vec<Vec<char>>,
	dots: &[(usize, usize)],
	dot_offset: usize,
	total_traces: usize,
) -> bool {
	if dot_offset >= dots.len() {
		return is_solved(grid);
	}

	for i in dot_offset..dots.len() {
		let (r, c) = dots[i];
		if grid[r][c] != '.' {
			if let Some(loop_len) = walk_loop(&grid, r, c) {
				if loop_len != total_traces {
					return false;
				} else {
					return true;
				}
			}

			continue;
		}

		let connections = get_trace_connections(r, c, grid, true /*allow_dot*/);
		for trace in ['|', '-', '7', 'F', 'J', 'L'] {
			if can_place(trace, &connections) {
				grid[r][c] = trace;

				if !is_grid_valid(&grid, true /*allow_dots*/) {
					continue;
				}

				let mut sub_grid = grid.clone();
				fill_unambiguous(&mut sub_grid);

				if let Some(loop_len) = walk_loop(&sub_grid, r, c)
					&& loop_len != total_traces
				{
					continue;
				}

				let solved = sub_solve(&mut sub_grid, dots, i + 1, total_traces);

				if solved {
					*grid = sub_grid;
					return true;
				}
			}
		}

		// Put the blank back in, and return false, since none of the candidates led to a solution
		// which means we need to backtrack in our solving
		grid[r][c] = '.';
		break;
	}

	return false;
}

fn part2(mut grid: Vec<Vec<char>>) -> usize {
	let todos: Vec<(usize, usize)> = grid
		.iter()
		.enumerate()
		.flat_map(|(r, row)| {
			row.iter()
				.enumerate()
				.filter(|(_, ch)| *ch == &'.')
				.map(|(c, _)| (r, c))
				.collect::<Vec<(usize, usize)>>()
		})
		.collect();

	let total_traces = grid
		.iter()
		.map(|row| row.iter().filter(|ch| *ch != &'#').count())
		.sum::<usize>();

	let solved = sub_solve(&mut grid, &todos, 0, total_traces);

	println!("Solved part 2? {}", solved);
	print_grid(&grid);

	return total_print_time(&grid);
}

fn total_print_time(grid: &Vec<Vec<char>>) -> usize {
	let mut cost = 0;
	for r in 0..grid.len() {
		for c in 0..grid[r].len() {
			let base_print_time = print_time(&grid[r][c]);
			let position_factor = 1 + r + (c * 1000);
			cost += base_print_time * position_factor;
		}
	}
	return cost;
}

pub fn solve(inputs: Vec<String>) {
	let orig_grid = inputs
		.iter()
		.map(|line| line.chars().collect_vec())
		.collect_vec();

	let mut grid = orig_grid.clone();

	while fill_unambiguous(&mut grid) {}

	let part1 = total_print_time(&grid);
	println!("Part 1: {part1}");

	let part2 = part2(grid);
	println!("Part 2: {part2}");
}
