use std::{num::ParseIntError, str::FromStr};

use aoc::input;

aoc::test::test_part!(test1, part1, 27248337);
aoc::test::test_part!(test2, part2, ?);

pub fn part1() -> i64 {
	let mut acc = 2026;
	input!().lines().for_each(|line| {
		let Instruction { op, cond } = line.parse::<Instruction>().unwrap();
		if let Some(cond) = cond
			&& !(cond.cmp)(acc, cond.value)
		{
			return;
		}
		match op {
			Op::Add(n) => acc += n,
			Op::SubFrom(n) => acc = n - acc,
		}
	});
	acc
}

pub fn part2() -> usize {
	0
}

struct Instruction {
	op: Op,
	cond: Option<Condition>,
}

impl FromStr for Instruction {
	type Err = ParseIntError;

	fn from_str(s: &str) -> Result<Self, Self::Err> {
		let s = s.trim_prefix("acc = ");
		let (op, cond) = match s.split_once(" if ") {
			None => (s, None),
			Some((op, cond)) => {
				let cond = if let Some(rest) = cond.strip_prefix("acc < ") {
					Condition {
						cmp: |a, b| a < b,
						value: rest.parse()?,
					}
				} else {
					Condition {
						cmp: |a, b| a > b,
						value: cond.trim_prefix("acc > ").parse()?,
					}
				};
				(op, Some(cond))
			}
		};
		let op = match op.strip_prefix("acc + ") {
			Some(n) => Op::Add(n.parse()?),
			None => Op::SubFrom(op.trim_suffix(" - acc").parse()?),
		};
		Ok(Instruction { op, cond })
	}
}

enum Op {
	Add(i64),
	SubFrom(i64),
}

struct Condition {
	cmp: fn(i64, i64) -> bool,
	value: i64,
}
