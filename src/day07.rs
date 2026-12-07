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

fn extrapolate(c1: &Coord, c2: &Coord) -> Coord {
	(c2.0 + (c2.0 - c1.0), c2.1 + (c2.1 - c1.1))
}

pub fn solve(inputs: Vec<String>) {
	let directions: Vec<(String, Direction)> = inputs
		.iter()
		.map(|line| Direction::from_string(line))
		.collect();

	let mut locations = HashMap::new();
	loop {
		let starting_location_count = locations.len();
		for (k, v) in &directions {
			match v {
				Direction::Absolute(coord) => {
					if !locations.contains_key(k) {
						locations.insert(k.clone(), coord.clone());
					}
				}
				Direction::Relative(from, offset) => {
					if !locations.contains_key(k)
						&& let Some(from_pt) = locations.get(from)
					{
						locations
							.insert(k.clone(), ((from_pt.0 + offset.0), (from_pt.1 + offset.1)));
					}
					if !locations.contains_key(from)
						&& let Some(from_pt) = locations.get(k)
					{
						locations.insert(
							from.clone(),
							((from_pt.0 - offset.0), (from_pt.1 - offset.1)),
						);
					}
				}
				Direction::Between(a, b) => {
					if !locations.contains_key(k)
						&& let Some(pt1) = locations.get(a)
						&& let Some(pt2) = locations.get(b)
					{
						locations.insert(k.clone(), midpoint(pt1, pt2));
					}
					if !locations.contains_key(a)
						&& let Some(pt1) = locations.get(b)
						&& let Some(pt2) = locations.get(k)
					{
						locations.insert(a.clone(), extrapolate(pt1, pt2));
					}
					if !locations.contains_key(b)
						&& let Some(pt1) = locations.get(a)
						&& let Some(pt2) = locations.get(k)
					{
						locations.insert(b.clone(), extrapolate(pt1, pt2));
					}
				}
			};
		}
		if locations.len() == starting_location_count {
			break; // No progress
		}
	}

	let part1 = locations.get("SHOVEL").unwrap();
	println!("Part 1: {},{}", part1.0, part1.1);

	if let Some(part2) = locations.get("X") {
		println!("Part 2: {},{}", part2.0, part2.1);
	} else {
		println!("Failed to solve part 2  :-(");
	}
}
