fn get_pw_char(seed: &Vec<char>, offset: usize) -> char {
	if offset < seed.len() {
		return seed[offset];
	}

	let mut start = seed.len();
	for n in 1.. {
		let end = start + n;
		if offset < end {
			let src = n - 1 + (end - offset - 1);
			return get_pw_char(seed, src);
		}

		start += n;
	}

	unreachable!("Oops");
}

pub fn solve(inputs: Vec<String>) {
	let seed = inputs[0].strip_prefix("Seed: ").unwrap().chars().collect();
	let pw_start = inputs[1]
		.strip_prefix("Password start: ")
		.unwrap()
		.parse::<usize>()
		.unwrap();
	let pw_length = inputs[2]
		.strip_prefix("Password length: ")
		.unwrap()
		.parse::<usize>()
		.unwrap();

	let part1 = ((pw_start - 1)..(pw_start - 1 + pw_length))
		.map(|i| get_pw_char(&seed, i))
		.collect::<String>();
	println!("Part 1: {part1}");

	let part2 = ((pw_start + 100000000000000 - 1)..(pw_start + 100000000000000 - 1 + pw_length))
		.map(|i| get_pw_char(&seed, i))
		.collect::<String>();
	println!("Part 2: {part2}");
}
