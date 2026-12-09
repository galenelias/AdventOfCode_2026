use crate::itertools::Itertools;
use std::collections::HashSet;

#[derive(Eq, PartialEq, Hash, Debug)]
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
) -> HashSet<Direction> {
	let mut result = HashSet::new();

	if r > 0 && does_trace_connect(&grid[r - 1][c], Direction::Down, allow_dot) {
		result.insert(Direction::Up);
	}
	if r < grid.len() - 1 && does_trace_connect(&grid[r + 1][c], Direction::Up, allow_dot) {
		result.insert(Direction::Down);
	}
	if c > 0 && does_trace_connect(&grid[r][c - 1], Direction::Right, allow_dot) {
		result.insert(Direction::Left);
	}
	if c < grid[r].len() - 1 && does_trace_connect(&grid[r][c + 1], Direction::Left, allow_dot) {
		result.insert(Direction::Right);
	}

	return result;
}

fn try_place_trace(r: usize, c: usize, grid: &Vec<Vec<char>>) -> Option<char> {
	for allow_dot in [false, true] {
		let c = get_trace_connections(r, c, grid, allow_dot);

		if c.len() == 2 {
			if c.contains(&Direction::Up) && c.contains(&Direction::Down) {
				return Some('|');
			} else if c.contains(&Direction::Left) && c.contains(&Direction::Right) {
				return Some('-');
			} else if c.contains(&Direction::Down) && c.contains(&Direction::Right) {
				return Some('F');
			} else if c.contains(&Direction::Down) && c.contains(&Direction::Left) {
				return Some('7');
			} else if c.contains(&Direction::Up) && c.contains(&Direction::Right) {
				return Some('L');
			} else if c.contains(&Direction::Up) && c.contains(&Direction::Left) {
				return Some('J');
			} else {
				unreachable!();
			}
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

pub fn solve(inputs: Vec<String>) {
	let orig_grid = inputs
		.iter()
		.map(|line| line.chars().collect_vec())
		.collect_vec();

	let mut grid = orig_grid.clone();

	loop {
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

		if !did_write {
			break;
		}
	}

	for row in &grid {
		println!("{}", row.iter().collect::<String>());
	}

	let mut part1 = 0;

	for r in 0..grid.len() {
		for c in 0..grid[r].len() {
			let base_print_time = print_time(&grid[r][c]);
			let position_factor = 1 + r + (c * 1000);
			part1 += base_print_time * position_factor;
		}
	}
	println!("Part 1: {part1}");
}
