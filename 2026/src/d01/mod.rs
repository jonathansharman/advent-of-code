use std::{
	cmp::Reverse,
	collections::{BinaryHeap, HashMap},
	iter,
};

use aoc::input::{ParseLines, input};

aoc::test::test_part!(test1, part1, 687028804);
aoc::test::test_part!(test2, part2, ?);

pub fn part1() -> usize {
	solve(|a| a, |(_, count)| count)
}

pub fn part2() -> usize {
	solve(Reverse, |Reverse((_, count))| count)
}

fn solve<T: Ord>(
	wrap: fn((usize, usize)) -> T,
	unwrap: fn(T) -> usize,
) -> usize {
	let mut counts = input!()
		.parse_lines::<usize>()
		.fold(HashMap::<usize, usize>::new(), |mut acc, id| {
			*acc.entry(id).or_default() += 1;
			acc
		})
		.into_iter()
		.map(|(id, count)| wrap((count, id)))
		.collect::<BinaryHeap<_>>();
	iter::from_fn(|| counts.pop().map(unwrap)).take(3).product()
}
