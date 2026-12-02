use aoc::input;

aoc::test::test_part!(test1, part1, 3969);
aoc::test::test_part!(test2, part2, ?);

pub fn part1() -> i32 {
	let mut position = index('r');
	let mut distance = 0;
	for c in input!().chars() {
		let new_position = index(c);
		let diff = new_position - position;
		if diff == 0 {
			distance += 6;
		} else {
			distance += (diff + 6) % 6;
		}
		position = new_position;
	}
	distance
}

pub fn part2() -> usize {
	0
}

fn index(c: char) -> i32 {
	match c {
		'r' => 0,
		'o' => 1,
		'y' => 2,
		'g' => 3,
		'b' => 4,
		'v' => 5,
		_ => panic!("unrecognized waypoint"),
	}
}
