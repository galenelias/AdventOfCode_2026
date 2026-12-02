use crate::itertools::Itertools;

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
const NUM_WAYPOINTS: usize = 6;

fn calc_dist(program: &[char]) -> usize {
	let mut i: usize = 0;
	let mut dist = 0;

	for c in program {
		loop {
			i = (i + 1) % NUM_WAYPOINTS;
			dist += 1;

			if WAYPOINTS[i] == *c {
				break;
			}
		}
	}

	return dist;
}

pub fn solve(inputs: Vec<String>) {
	let program = inputs[0].chars().collect_vec();

	let mut max_program = String::new();
	let mut available_chars = program.iter().cloned().counts();

	let mut cur_char = 'r';
	for _ in 0..program.len() {
		let cur_index = WAYPOINTS.iter().position(|c| c == &cur_char).unwrap();
		for x in (1..=6).rev() {
			if available_chars
				.get(&WAYPOINTS[(cur_index + x) % NUM_WAYPOINTS])
				.unwrap_or(&0)
				> &0
			{
				cur_char = WAYPOINTS[(cur_index + x) % NUM_WAYPOINTS];
				max_program.push(cur_char);
				*available_chars.get_mut(&cur_char).unwrap() -= 1;
				break;
			}
		}
	}

	println!("Part 1: {}", calc_dist(&program));
	println!("Part 2: {}", calc_dist(&max_program.chars().collect_vec()));
}
