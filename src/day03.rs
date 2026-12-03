pub fn solve(inputs: Vec<String>) {
	let grid: Vec<Vec<char>> = inputs.iter().map(|line| line.chars().collect()).collect();
	let rows = grid.len();
	let cols = grid[0].len();

	let mut part1 = 0;
	let mut part2 = 0;

	for r in 0..rows {
		for c in 0..cols {
			if grid[r][c] == '#' {
				// Create vector representing the first side of the square, and walk it around
				// to create all 3 additional points
				for dr in 0..(rows - r).min(c + 1) {
					for dc in 1..(rows - r - dr).min(cols - c) {
						if grid[r + dr][c + dc] == '#'
							&& grid[r + dr + dc][c + dc - dr] == '#'
							&& grid[r + dc][c - dr] == '#'
						{
							if dr == 0 {
								part1 += 1;
							}
							part2 += 1;
						}
					}
				}
			}
		}
	}
	println!("Part 1: {part1}");
	println!("Part 1: {part2}");
}
