use crate::itertools::Itertools;

fn min_pattern_len(barcode: &[char]) -> usize {
	for pattern_len in 1..=barcode.len() {
		if let Some(res) = sub_solve(&barcode, pattern_len, 0) {
			return res;
		}
	}
	unreachable!("pattern of length N will should always work")
}

fn sub_solve(barcode: &[char], pattern_len: usize, start_offset: usize) -> Option<usize> {
	if start_offset == pattern_len {
		return Some(pattern_len);
	}

	for ch in ['r', 'o', 'y', 'g', 'b', 'v'] {
		let all_match = (start_offset..barcode.len())
			.step_by(pattern_len)
			.all(|i| barcode[i] == '?' || barcode[i] == ch);

		if all_match && sub_solve(barcode, pattern_len, start_offset + 1).is_some() {
			return Some(pattern_len);
		}
	}

	return None;
}

pub fn solve(inputs: Vec<String>) {
	let part1 = inputs
		.iter()
		.map(|line| min_pattern_len(&line.chars().collect_vec()))
		.sum::<usize>();
	println!("Part 1: {part1}");

	let part2 = min_pattern_len(&inputs.iter().join("").chars().collect_vec());
	println!("Part 2: {part2}");
}
