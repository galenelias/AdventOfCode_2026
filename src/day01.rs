use crate::itertools::Itertools;

pub fn solve(inputs: Vec<String>) {
	let counts = inputs
		.into_iter()
		.map(|line| line.parse::<u64>().unwrap())
		.counts();

	let part1 = counts
		.iter()
		.k_largest_by_key(3, |&(_, count)| *count)
		.map(|(id, _)| *id)
		.product::<u64>();

	let part2 = counts
		.iter()
		.k_smallest_by_key(3, |&(_, count)| *count)
		.map(|(id, _)| *id)
		.product::<u64>();

	println!("Part 1: {part1}",);
	println!("Part 2: {part2}")
}
