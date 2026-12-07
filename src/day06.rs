use crate::itertools::Itertools;
use std::collections::{HashMap, HashSet, VecDeque};

fn solve_dists(
	connections: &HashMap<usize, HashSet<usize>>,
	start: usize,
) -> HashMap<usize, usize> {
	let mut visited = HashSet::new();
	let mut queue = VecDeque::new();
	let mut distances = HashMap::new();
	queue.push_back((start, 0));

	while let Some((node, dist)) = queue.pop_front() {
		if !visited.insert(node) {
			continue;
		}

		distances.insert(node, dist);
		for edge in connections.get(&node).unwrap() {
			queue.push_back((*edge, dist + 1));
		}
	}

	return distances;
}

fn rotate_grid(grid: &Vec<Vec<usize>>) -> Vec<Vec<usize>> {
	let mut new_grid = vec![vec![0; grid[0].len()]; grid.len()];

	for r in 0..grid.len() {
		for c in 0..grid[r].len() {
			new_grid[c][r] = grid[r][c];
		}
	}

	return new_grid;
}

fn flip_grid(grid: &Vec<Vec<usize>>, horizontal: bool, vertical: bool) -> Vec<Vec<usize>> {
	let mut new_grid = vec![vec![0; grid[0].len()]; grid.len()];

	for r in 0..grid.len() {
		for c in 0..grid[r].len() {
			let dest_r = if vertical { grid.len() - 1 - r } else { r };
			let dest_c = if horizontal { grid.len() - 1 - c } else { c };
			new_grid[dest_r][dest_c] = grid[r][c];
		}
	}

	return new_grid;
}

fn find_node(grid: &Vec<Vec<usize>>, node: usize) -> (usize, usize) {
	for r in 0..grid.len() {
		for c in 0..grid.len() {
			if grid[r][c] == node {
				return (r, c);
			}
		}
	}
	unreachable!()
}

pub fn solve(inputs: Vec<String>) {
	let mut nodes = HashSet::new();
	let mut connections = HashMap::<usize, HashSet<usize>>::new();

	for line in inputs {
		let (src, dests) = line.split_once("-").unwrap();

		let src = src.parse::<usize>().unwrap();
		let dests = dests
			.split(",")
			.map(|dest| dest.parse::<usize>().unwrap())
			.collect_vec();

		nodes.insert(src);

		for dest in dests {
			nodes.insert(dest);

			connections.entry(src).or_default().insert(dest);
			connections.entry(dest).or_default().insert(src);
		}
	}

	// Find corners
	let corners = connections
		.iter()
		.filter(|(_, value)| value.len() == 2)
		.map(|(k, _)| k)
		.cloned()
		.collect_vec();

	let edges = connections
		.iter()
		.filter(|(_, value)| value.len() == 3)
		.map(|(k, _)| k)
		.cloned()
		.collect::<HashSet<usize>>();

	println!("Corners: {:?}", corners);

	let corner_distances = solve_dists(&connections, corners[0]);
	let dist_to_corner2 = corner_distances.get(&corners[1]).unwrap();
	let dist_to_corner3 = corner_distances.get(&corners[2]).unwrap();
	let dist_to_corner4 = corner_distances.get(&corners[3]).unwrap();

	let side_len = *dist_to_corner2.min(dist_to_corner3).min(dist_to_corner4);

	let adjacent_corner = if dist_to_corner2 == &side_len {
		corners[1]
	} else {
		corners[2]
	};

	let corner_distances2 = solve_dists(&connections, adjacent_corner);

	let mut bottom_edge = edges
		.iter()
		.filter(|n| {
			corner_distances.get(n).unwrap() < &side_len
				&& corner_distances2.get(n).unwrap() < &side_len
		})
		.cloned()
		.collect_vec();

	bottom_edge.sort_by_key(|n| corner_distances.get(n).unwrap());

	let mut grid = vec![vec![0; side_len + 1]; side_len + 1];
	grid[0][0] = corners[0];
	grid[0][side_len] = adjacent_corner;

	let mut used_nodes = HashSet::new();
	used_nodes.insert(corners[0]);
	used_nodes.insert(adjacent_corner);

	for i in 0..bottom_edge.len() {
		grid[0][1 + i] = bottom_edge[i];
		used_nodes.insert(bottom_edge[i]);
	}

	for r in 0..side_len {
		for c in 0..=side_len {
			for edge in connections.get(&grid[r][c]).unwrap() {
				if used_nodes.insert(*edge) {
					grid[r + 1][c] = *edge;
				}
			}
		}
	}

	let pt1 = find_node(&grid, 1);
	let pt2 = find_node(&grid, 2);
	let delta = (
		pt2.0 as isize - pt1.0 as isize,
		pt2.1 as isize - pt1.1 as isize,
	);

	if delta.0.abs() != 18 {
		grid = rotate_grid(&grid);
	}

	let pt1 = find_node(&grid, 1);
	let pt2 = find_node(&grid, 2);
	let delta = (
		pt2.0 as isize - pt1.0 as isize,
		pt2.1 as isize - pt1.1 as isize,
	);

	if delta.0 == 18 {
		grid = flip_grid(&grid, false /*horizontal*/, true /*vertical*/);
	}

	if delta.1 == -29 {
		grid = flip_grid(&grid, true /*horizontal*/, false /*vertical*/);
	}

	let pt1 = find_node(&grid, 1);
	let correction = (47 - pt1.0 as isize, 30 - pt1.1 as isize);

	println!("Part 1: {:?}", grid[side_len / 2][side_len / 2]);

	let pt2026 = find_node(&grid, 2026);
	println!(
		"2026: {},{}",
		pt2026.0 as isize + correction.0,
		pt2026.1 as isize + correction.1
	);
}
