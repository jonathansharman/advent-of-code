use aoc::input;

aoc::test::test_part!(test1, part1, 7964);
aoc::test::test_part!(test2, part2, 1579);

pub fn part1() -> usize {
	input!().lines().map(fewest_instructions).sum()
}

pub fn part2() -> usize {
	let mut program = input!().to_owned();
	program.retain(|c| !c.is_whitespace());
	fewest_instructions(&program)
}

fn fewest_instructions(barcode: &str) -> usize {
	let barcode = barcode.as_bytes();
	'chunk_size: for chunk_size in 1..barcode.len() {
		for i in 0..chunk_size {
			let mut requirement = b'?';
			for chunk in 0..barcode.len().div_ceil(chunk_size) {
				let j = chunk * chunk_size + i;
				if j >= barcode.len() {
					continue;
				}
				let instruction = barcode[j];
				if instruction != b'?' {
					if requirement == b'?' {
						requirement = instruction;
					} else if instruction != requirement {
						continue 'chunk_size;
					}
				}
			}
		}
		return chunk_size;
	}
	barcode.len()
}
