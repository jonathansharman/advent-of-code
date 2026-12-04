use aoc::input;

aoc::test::test_part!(test1, part1, 7964);
aoc::test::test_part!(test2, part2, ?);

pub fn part1() -> usize {
	input!()
		.lines()
		.map(|line| {
			let barcode = line.as_bytes();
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
		})
		.sum()
}

pub fn part2() -> usize {
	0
}
