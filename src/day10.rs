use crate::itertools::Itertools;
use std::{
	cmp::Ordering,
	collections::{BinaryHeap, HashSet, VecDeque},
};

type Coord = (usize, usize);

fn shelter_robot(grid: &Vec<Vec<char>>, start_r: usize, start_c: usize) -> (usize, Coord) {
	let mut queue = VecDeque::new();
	let mut visited = HashSet::new();

	queue.push_back(((start_r, start_c), 0));
	while let Some(((r, c), steps)) = queue.pop_front() {
		if grid[r][c] == 'S' {
			return (steps, (r, c));
		} else if grid[r][c] == '#' {
			continue;
		}

		if !visited.insert((r, c)) {
			continue;
		}

		if r > 0 {
			queue.push_back(((r - 1, c), steps + 1));
		}
		if r < grid.len() - 1 {
			queue.push_back(((r + 1, c), steps + 1));
		}
		if c > 0 {
			queue.push_back(((r, c - 1), steps + 1));
		}
		if c < grid[r].len() - 1 {
			queue.push_back(((r, c + 1), steps + 1));
		}
	}

	unreachable!()
}

fn extract_robots(grid: &mut Vec<Vec<char>>) -> Vec<(usize, usize)> {
	let robots = grid
		.iter()
		.enumerate()
		.flat_map(|(r, row)| {
			row.iter()
				.enumerate()
				.filter(|(_, ch)| *ch == &'@')
				.map(|(c, _)| (r, c))
				.collect_vec()
		})
		.collect_vec();

	// Replace robots with empty spots
	for (r, c) in &robots {
		grid[*r][*c] = '.';
	}

	return robots;
}

fn shelter_robots(mut grid: Vec<Vec<char>>) -> usize {
	let robots = extract_robots(&mut grid);
	return robots
		.iter()
		.map(|(r, c)| shelter_robot(&grid, *r, *c).0)
		.sum::<usize>();
}

#[derive(Clone, Eq, PartialEq)]
struct State {
	robots: Vec<(usize, usize)>,
	steps: usize,
	f_score: usize, // g_score + heuristic
}

// Flip ordering so BinaryHeap acts as a min-heap
impl Ord for State {
	fn cmp(&self, other: &Self) -> Ordering {
		other
			.f_score
			.cmp(&self.f_score)
			// Tie-breaker: prefer higher g_score (closer to goal)
			.then_with(|| self.steps.cmp(&other.steps))
	}
}

impl PartialOrd for State {
	fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
		Some(self.cmp(other))
	}
}

fn find_shelters(grid: &Vec<Vec<char>>, robots: &Vec<(usize, usize)>) -> Vec<(usize, usize)> {
	robots
		.iter()
		.map(|(r, c)| shelter_robot(&grid, *r, *c).1)
		.collect_vec()
}

fn manhattan_distance(a: &Coord, b: &Coord) -> usize {
	a.0.abs_diff(b.0) + b.1.abs_diff(b.1)
}

fn get_f_score(robots: &[Coord], shelters: &[Coord]) -> usize {
	robots
		.iter()
		.zip(shelters.iter())
		.map(|(r, s)| manhattan_distance(r, s))
		.sum::<usize>()
}

fn shelter_all_robots(mut grid: Vec<Vec<char>>) -> usize {
	let start_robots = extract_robots(&mut grid);
	let shelters = find_shelters(&grid, &start_robots);

	let mut queue = BinaryHeap::new();
	let mut visited = HashSet::new();

	queue.push(State {
		steps: 0,
		f_score: get_f_score(&start_robots, &shelters),
		robots: start_robots,
	});
	while let Some(State {
		robots,
		steps,
		f_score: _,
	}) = queue.pop()
	{
		if visited.contains(&robots) {
			continue;
		}

		if robots.iter().all(|(r, c)| grid[*r][*c] == 'S') {
			return steps;
		}

		visited.insert(robots.clone());

		for (dr, dc) in [(-1isize, 0), (1, 0), (0, -1isize), (0, 1)] {
			let mut new_robots = robots.clone();
			for (r, c) in &mut new_robots {
				let new_r = r.checked_add_signed(dr).unwrap();
				let new_c = c.checked_add_signed(dc).unwrap();

				if grid[new_r][new_c] != '#' {
					*r = new_r;
					*c = new_c;
				}
			}
			if !visited.contains(&new_robots) {
				let f_score = steps + 1 + get_f_score(&new_robots, &shelters);
				queue.push(State {
					robots: new_robots,
					steps: steps + 1,
					f_score,
				});
			}
		}
	}

	unreachable!()
}

pub fn solve(inputs: Vec<String>) {
	let regions = inputs
		.split(|line| line.is_empty())
		.map(|region| {
			region
				.iter()
				.map(|line| line.chars().collect_vec())
				.collect_vec()
		})
		.collect_vec();

	let part1 = regions
		.iter()
		.map(|grid| shelter_robots(grid.clone()))
		.product::<usize>();
	println!("Part 1: {part1}");

	let part2 = regions
		.iter()
		.map(|grid| shelter_all_robots(grid.clone()))
		.product::<usize>();
	println!("Part 2: {part2}");
}
