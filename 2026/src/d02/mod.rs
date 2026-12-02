use aoc::input;

aoc::test::test_part!(test1, part1, 3969);
aoc::test::test_part!(test2, part2, 6463);

pub fn part1() -> i32 {
	distance(input!().chars().map(index))
}

pub fn part2() -> i32 {
	let mut instructions =
		input!()
			.chars()
			.map(index)
			.fold([0; 6], |mut acc, waypoint| {
				acc[waypoint as usize] += 1;
				acc
			});
	let mut position = 0;
	let mut get_waypoint = |position| -> Option<i32> {
		for offset in 0..6 {
			let candidate = wrap(position - offset);
			if instructions[candidate as usize] > 0 {
				instructions[candidate as usize] -= 1;
				return Some(candidate);
			}
		}
		None
	};
	let mut program = Vec::new();
	while let Some(waypoint) = get_waypoint(position) {
		program.push(waypoint);
		position = waypoint;
	}
	distance(program.into_iter())
}

fn distance(program: impl Iterator<Item = i32>) -> i32 {
	let mut position = 0;
	let mut distance = 0;
	for instruction in program {
		let diff = instruction - position;
		if diff == 0 {
			distance += 6;
		} else {
			distance += wrap(diff);
		}
		position = instruction;
	}
	distance
}

fn wrap(position: i32) -> i32 {
	(position + 6) % 6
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
