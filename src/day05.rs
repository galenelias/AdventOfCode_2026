use crate::itertools::Itertools;
use std::collections::HashSet;

#[derive(Debug)]
enum Button {
	Digit(u32),
	Mult(u32),
	Div(u32),
	Replace(u32, u32),
	Oct,
	Bksp,
}

impl Button {
	fn from_string(s: &str) -> Button {
		let chars = s.chars().collect_vec();
		if s.len() == 3 {
			return Button::Digit(chars[1].to_digit(10).unwrap());
		} else if chars[1] == '*' {
			return Button::Mult(chars[2].to_digit(10).unwrap());
		} else if chars[1] == '/' {
			return Button::Div(chars[2].to_digit(10).unwrap());
		} else if chars[2] == '-' {
			return Button::Replace(
				chars[1].to_digit(10).unwrap(),
				chars[4].to_digit(10).unwrap(),
			);
		} else if s == "[oct]" {
			return Button::Oct;
		} else if s == "[bksp]" {
			return Button::Bksp;
		} else {
			unreachable!("Unexpected");
		}
	}
}

fn apply_button(input: u32, button: &Button) -> u32 {
	match button {
		Button::Digit(n) => input * 10 + n,
		Button::Mult(n) => input * n,
		Button::Div(n) => input / n,
		Button::Replace(from, to) => input
			.to_string()
			.replace(char::from_digit(*from, 10).unwrap(), &to.to_string())
			.parse()
			.unwrap(),
		Button::Oct => format!("{input:o}").parse().unwrap(),
		Button::Bksp => input / 10,
	}
}

pub fn solve(inputs: Vec<String>) {
	let buttons = inputs[0].split(" ").map(Button::from_string).collect_vec();
	let mut results = HashSet::<u32>::new();
	results.insert(0);

	for round in 1.. {
		let results_clone = results.clone();

		for num in &results_clone {
			for btn in &buttons {
				let result = apply_button(*num, btn);
				if result <= 9999 {
					results.insert(result);
				}
			}
		}

		if round == 3 {
			println!("Part 1: {}", results.iter().sum::<u32>());
		} else if results_clone.len() == results.len() {
			break;
		}
	}

	println!("Part 2: {}", results.iter().sum::<u32>());
}
