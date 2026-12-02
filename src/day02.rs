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
	let available_chars = program.iter().cloned().counts();

	for ch in ['r', 'v', 'b', 'g', 'y', 'o'] {
		max_program.extend(std::iter::repeat_n(
			ch,
			*available_chars.get(&ch).unwrap_or(&0),
		));
	}

	println!("Part 1: {}", calc_dist(&program));
	println!("Part 2: {}", calc_dist(&max_program.chars().collect_vec()));
}
