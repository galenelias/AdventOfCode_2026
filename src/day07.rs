use itertools::all;

use crate::{
	day07::Direction::{Absolute, Between},
	itertools::Itertools,
};
use std::collections::HashMap;

type Coord = (i32, i32);

#[derive(Debug)]
enum Direction {
	Absolute(Coord),
	Relative(String, Coord),
	Between(String, String),
}

fn parse_coord(s: &str) -> Coord {
	let (x, y) = s.split_once(",").unwrap();
	(x.parse::<i32>().unwrap(), y.parse::<i32>().unwrap())
}

impl Direction {
	fn from_string(input: &str) -> (String, Direction) {
		let (location, rest) = input.split_once(" is ").unwrap();
		let location = location.to_owned();
		if let Some(coord) = rest.strip_prefix("at ") {
			(location, Direction::Absolute(parse_coord(coord)))
		} else if let Some(rest) = rest.strip_prefix("between ") {
			let (first, second) = rest.split_once(" and ").unwrap();
			(
				location,
				Direction::Between(first.to_owned(), second.to_owned()),
			)
		} else if let Some((first, second)) = rest.split_once(" from ") {
			(
				location,
				Direction::Relative(second.to_owned(), parse_coord(first)),
			)
		} else {
			unreachable!("Unexpected input");
		}
	}
}

fn midpoint(c1: &Coord, c2: &Coord) -> Coord {
	(((c1.0 + c2.0) / 2), ((c1.1 + c2.1) / 2))
}

fn resolve_position(locations: &HashMap<String, Direction>, location: &str) -> Coord {
	let entry = locations
		.get(location)
		.expect(&format!("Can't locate {location}"));

	match entry {
		Direction::Absolute(coord) => coord.clone(),
		Direction::Between(a, b) => midpoint(
			&resolve_position(locations, a),
			&resolve_position(locations, b),
		),
		Direction::Relative(from, offset) => {
			let pt = resolve_position(locations, from);
			((pt.0 + offset.0), (pt.1 + offset.1))
		}
	}
}

pub fn solve(inputs: Vec<String>) {
	let directions: HashMap<String, Direction> = inputs
		.iter()
		.map(|line| Direction::from_string(line))
		.collect();

	let shovel_pos = resolve_position(&directions, "SHOVEL");
	println!("Part 1: {},{}", shovel_pos.0, shovel_pos.1);

	// let x_pos = resolve_position(&directions, "X");
	// println!("Part 2: {},{}", x_pos.0, x_pos.1);

	let all_positions = directions
		.iter()
		.map(|(k, v)| (k, resolve_position(&directions, k)))
		.collect_vec();

	println!("{:?}", all_positions);
}
