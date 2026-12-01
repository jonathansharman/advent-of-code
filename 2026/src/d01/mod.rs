use std::{
	cmp::Reverse,
	collections::{BinaryHeap, HashMap},
	iter,
};

use aoc::input::{ParseLines, input};

aoc::test::test_part!(test1, part1, 687028804);
aoc::test::test_part!(test2, part2, 312967830);

pub fn part1() -> usize {
	solve(false)
}

pub fn part2() -> usize {
	solve(true)
}

fn solve(min: bool) -> usize {
	let mut counts = input!()
		.parse_lines::<usize>()
		.fold(HashMap::<usize, i64>::new(), |mut acc, id| {
			*acc.entry(id).or_default() += 1;
			acc
		})
		.into_iter()
		.map(|(id, count)| (if min { -count } else { count }, id))
		.collect::<BinaryHeap<_>>();
	iter::from_fn(|| counts.pop().map(|(_, id)| id))
		.take(3)
		.product()
}
