use aoc::input;

aoc::test::test_part!(test1, part1, "gvhjrvqpmrhjqpmg");
aoc::test::test_part!(test2, part2, ?);

pub fn part1() -> String {
	Password::parse().compute()
}

pub fn part2() -> usize {
	0
}

struct Password {
	seed: &'static str,
	start: usize,
	len: usize,
}

impl Password {
	fn parse() -> Self {
		let mut lines = input!().lines();
		let mut get = |prefix| lines.next().unwrap().trim_prefix(prefix);
		Password {
			seed: get("Seed: "),
			start: get("Password start: ").parse::<usize>().unwrap() - 1,
			len: get("Password length: ").parse().unwrap(),
		}
	}

	fn compute(&self) -> String {
		let mut sentence = self.seed.to_owned();
		let mut n = 0;
		while sentence.len() < self.start + self.len {
			let suffix: String = sentence[n..n + n + 1].chars().rev().collect();
			sentence += &suffix;
			n += 1;
		}
		sentence[self.start..self.start + self.len].to_owned()
	}
}
