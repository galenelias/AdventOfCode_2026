use crate::itertools::Itertools;

#[derive(Debug, Copy, Clone)]
enum Operation {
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
	operation: Operation,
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
			Operation::Add(val.parse::<i64>().unwrap())
		} else {
			let (val, _acc) = input.split_once(" - ").unwrap();
			Operation::Sub(val.parse::<i64>().unwrap())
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
			Operation::Add(val) => acc + val,
			Operation::Sub(val) => val - acc,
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

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Num {
	NegInf,
	Inf,
	Num(i64),
}

impl Num {
	fn add(&self, inc: i64) -> Num {
		match self {
			Num::NegInf | Num::Inf => self.clone(),
			Num::Num(val) => Num::Num(val + inc),
		}
	}

	fn sub_from(&self, from: i64) -> Num {
		match self {
			Num::NegInf => Num::Inf,
			Num::Inf => Num::NegInf,
			Num::Num(val) => Num::Num(from - val),
		}
	}
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct Range {
	begin: Num, // inclusive
	end: Num,   // inclusive
	count: usize,
}

impl Range {
	fn make_invalid() -> Range {
		Range {
			begin: Num::NegInf,
			end: Num::Inf,
			count: 0,
		}
	}

	fn after_start(&self, num: i64) -> bool {
		match self.begin {
			Num::NegInf => true,
			Num::Num(begin) => num >= begin,
			Num::Inf => unreachable!(),
		}
	}

	fn before_end(&self, num: i64) -> bool {
		match self.end {
			Num::NegInf => unreachable!(),
			Num::Num(end) => num <= end,
			Num::Inf => true,
		}
	}

	fn num_within(&self, num: i64) -> bool {
		self.after_start(num) && self.before_end(num)
	}

	fn is_valid(&self) -> bool {
		self.count > 0
			&& match (self.begin, self.end) {
				(Num::Num(v1), Num::Num(v2)) => v1 <= v2,
				_ => true,
			}
	}

	fn split_range(&self, num: i64) -> (Range, Range) {
		if self.num_within(num) {
			(
				Range {
					begin: self.begin,
					end: Num::Num(num),
					count: self.count,
				},
				Range {
					begin: Num::Num(num + 1),
					end: self.end,
					count: self.count,
				},
			)
		} else if !self.after_start(num) {
			// Range is entire before condition
			(Range::make_invalid(), self.clone())
		} else if !self.before_end(num) {
			// Range is entirely after condition
			(self.clone(), Range::make_invalid())
		} else {
			unreachable!()
		}
	}

	fn apply_instruction(&self, op: &Operation) -> Range {
		match op {
			Operation::Add(val) => {
				let begin = self.begin.add(*val);
				let end = self.end.add(*val);
				Range {
					begin,
					end,
					count: self.count,
				}
			}
			Operation::Sub(val) => {
				let begin = self.end.sub_from(*val); // val - X reverses the order of begin/end
				let end = self.begin.sub_from(*val); // val - X reverses the order of begin/end
				Range {
					begin,
					end,
					count: self.count,
				}
			}
		}
	}
}

// Sweep sorted boundary events: each range adds its count at begin and removes it
// at end + 1 (end is inclusive). Between events, the active count is constant;
// emit that region when the count changes, omitting gaps with count zero.
// Events with no net change leave adjacent equal-count regions joined.
// For example, [1, 5] count 1 and [4, 7] count 2 become
// [1, 3] count 1, [4, 5] count 3, and [6, 7] count 2.
// i128 permits end + 1 beyond i64::MAX and reserves MIN/MAX for infinities.
fn merge_ranges(ranges: &[Range]) -> Vec<Range> {
	let mut events = std::collections::BTreeMap::<i128, (usize, usize)>::new();
	for range in ranges.iter().filter(|range| range.is_valid()) {
		let begin = match range.begin {
			Num::NegInf => i128::MIN,
			Num::Num(val) => i128::from(val),
			Num::Inf => unreachable!(),
		};
		// Exclusive end points let starts and ends at the same position cancel.
		let end = match range.end {
			Num::Inf => i128::MAX,
			Num::Num(val) => i128::from(val) + 1,
			Num::NegInf => unreachable!(),
		};
		events.entry(begin).or_default().0 += range.count;
		events.entry(end).or_default().1 += range.count;
	}

	let mut result = Vec::new();
	let mut begin = i128::MIN;
	let mut count = 0;
	for (position, (added, removed)) in events {
		let next_count = count - removed + added;
		if next_count == count {
			continue;
		}
		if count > 0 {
			result.push(Range {
				begin: if begin == i128::MIN {
					Num::NegInf
				} else {
					Num::Num(i64::try_from(begin).expect("Merged range start exceeds i64"))
				},
				end: if position == i128::MAX {
					Num::Inf
				} else {
					Num::Num(i64::try_from(position - 1).expect("Merged range end exceeds i64"))
				},
				count,
			});
		}
		begin = position;
		count = next_count;
	}
	result
}

fn part2(instructions: &[Instruction], target: i64) -> usize {
	let mut ranges = vec![Range {
		begin: Num::NegInf,
		end: Num::Inf,
		count: 1,
	}];

	for instruction in instructions {
		let mut next_ranges = Vec::with_capacity(ranges.len());

		for range in ranges {
			if let Some(condition) = instruction.conditional {
				match condition {
					Condition::LT(val) => {
						let (r1, r2) = range.split_range(val - 1);
						next_ranges.push(r1.apply_instruction(&instruction.operation));
						next_ranges.push(r2);
					}
					Condition::GT(val) => {
						let (r1, r2) = range.split_range(val);
						next_ranges.push(r1);
						next_ranges.push(r2.apply_instruction(&instruction.operation));
					}
				}
			} else {
				next_ranges.push(range.apply_instruction(&instruction.operation));
			}
		}

		next_ranges.retain(|r| r.is_valid());
		ranges = merge_ranges(&next_ranges);
	}

	let count = ranges
		.iter()
		.filter(|range| range.is_valid() && range.num_within(target))
		.map(|range| range.count)
		.sum::<usize>();

	return count;
}

pub fn solve(inputs: Vec<String>) {
	let instructions = inputs
		.iter()
		.map(|line| Instruction::from_string(line))
		.collect_vec();

	let p1 = part1(&instructions, 2026);
	println!("Part 1: {p1}");

	let p2 = part2(&instructions, 2026);
	println!("Part 2: {p2}");
}
