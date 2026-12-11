use crate::itertools::Itertools;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Copy, Clone)]
enum Op {
	Add(i64),
	Sub(i64),
}

#[derive(Debug, Copy, Clone)]
enum Condition {
	GT(i64),
	LT(i64),
}

#[derive(Debug, Copy, Clone)]
struct Instruction {
	operation: Op,
	conditional: Option<Condition>,
}

impl Instruction {
	fn from_string(input: &str) -> Instruction {
		let mut input = input.strip_prefix("acc = ").unwrap();
		let conditional = if input.contains(" if ") {
			let (first, cond) = input.split_once(" if ").unwrap();
			input = first;
			let (_acc, op, val) = cond.split_whitespace().collect_tuple().unwrap();
			let val = val.parse::<i64>().unwrap();
			match op {
				"<" => Some(Condition::LT(val)),
				">" => Some(Condition::GT(val)),
				_ => unreachable!(),
			}
		} else {
			None
		};

		let operation = if input.contains(" + ") {
			let (_acc, val) = input.split_once(" + ").unwrap();
			Op::Add(val.parse::<i64>().unwrap())
		} else {
			let (val, _acc) = input.split_once(" - ").unwrap();
			Op::Sub(val.parse::<i64>().unwrap())
		};
		Instruction {
			operation,
			conditional,
		}
	}
}

fn part1(instructions: &[Instruction], input: i64) -> i64 {
	let mut acc = input;
	for instruction in instructions {
		let new_value = match instruction.operation {
			Op::Add(val) => acc + val,
			Op::Sub(val) => val - acc,
		};

		if let Some(condition) = instruction.conditional {
			if match condition {
				Condition::GT(val) => acc > val,
				Condition::LT(val) => acc < val,
			} {
				acc = new_value;
			}
		} else {
			acc = new_value;
		}
	}
	return acc;
}

fn part2_sub(instructions: &[Instruction], mut offset: usize, mut acc: i64) -> HashSet<i64> {
	if offset >= instructions.len() {
		return HashSet::from([acc]);
	}

	let mut result = HashSet::new();

	for i in offset..instructions.len() {
		let instruction = &instructions[i];

		let prev_acc = match instruction.operation {
			Op::Add(val) => acc - val,
			Op::Sub(val) => val - acc,
		};

		if let Some(condition) = instruction.conditional {
			if match condition {
				Condition::GT(val) => prev_acc > val,
				Condition::LT(val) => prev_acc < val,
			} {
				result.extend(part2_sub(instructions, i + 1, prev_acc)); // Previous condition did apply
			}
		} else {
			acc = prev_acc;
		}
	}

	return result;
}

fn part2(instructions: &[Instruction], output: i64) -> HashSet<i64> {
	let instructions = instructions.iter().cloned().rev().collect_vec();
	part2_sub(&instructions, 0, output)
}

pub fn solve(inputs: Vec<String>) {
	let instructions = inputs
		.iter()
		.map(|line| Instruction::from_string(line))
		.collect_vec();

	let p1 = part1(&instructions, 2026);
	println!("Part 1: {p1}");

	let p2 = part2(&instructions, 2026);
	// println!("Part 2: {}", p2.len());
	println!(
		"Part 2: {}",
		p2.iter()
			.filter(|&p| part1(&instructions, *p) == 2026)
			.count()
	);
	println!("Part 2: {:?}", p2.iter().sorted().collect_vec());

	// for p in p2 {
	// 	// println!("{p}");
	// 	println!("{}: {}", p, part1(&instructions, p));
	// }
}
