use crate::itertools::Itertools;

pub fn solve(inputs: Vec<String>) {
	let mut acc = 2026;

	for input in inputs {
		let mut input = input.strip_prefix("acc = ").unwrap();
		let conditional = if input.contains(" if ") {
			let (first, cond) = input.split_once(" if ").unwrap();
			input = first;
			Some(cond)
		} else {
			None
		};

		let new_val = if input.contains(" + ") {
			let (_acc, val) = input.split_once(" + ").unwrap();
			acc + val.parse::<i64>().unwrap()
		} else {
			let (val, _acc) = input.split_once(" - ").unwrap();
			val.parse::<i64>().unwrap() - acc
		};

		if let Some(cond) = conditional {
			if let Some((_acc, val)) = cond.split_once(" < ") {
				if acc < val.parse::<i64>().unwrap() {
					acc = new_val;
				}
			} else if let Some((_acc, val)) = cond.split_once(" > ") {
				if acc > val.parse::<i64>().unwrap() {
					acc = new_val;
				}
			} else {
				unreachable!();
			}
		} else {
			acc = new_val;
		}
	}
	println!("Part 1: {acc}");
}
