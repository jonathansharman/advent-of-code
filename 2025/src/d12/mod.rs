use std::collections::HashSet;

use aoc::{
	grid::{Grid, Vector},
	input,
};
use itertools::Itertools;

aoc::test::test_part!(test1, part1, ?);
aoc::test::test_part!(test2, part2, ?);

fn parse_shapes(
	lines: &mut impl Iterator<Item = &'static str>,
) -> Vec<Vec<Grid<bool>>> {
	let mut shapes = Vec::new();
	while let Some(&line) = lines.peekable().peek()
		&& line.ends_with(':')
	{
		lines.next();
		let mut shape: Grid<bool> = lines
			.map_while(|line| {
				(!line.is_empty()).then(|| line.chars().map(|c| c == '#'))
			})
			.collect();
		let mut congruency_set = HashSet::new();
		congruency_set.insert(shape.clone());
		for _ in 0..3 {
			shape.rotate_cw();
			congruency_set.insert(shape.clone());
		}
		shape.flip_horizontally();
		congruency_set.insert(shape.clone());
		for _ in 0..3 {
			shape.rotate_cw();
			congruency_set.insert(shape.clone());
		}
		shapes.push(congruency_set.into_iter().collect());
	}
	shapes
}

struct Region {
	_size: Vector,
	_shape_indices: Vec<usize>,
}

fn parse_regions(lines: impl Iterator<Item = &'static str>) -> Vec<Region> {
	lines
		.map(|line| {
			let (size, shape_indices) = line.split_once(": ").unwrap();
			let (cols, rows) = size
				.split('x')
				.map(|n| n.parse().unwrap())
				.collect_tuple()
				.unwrap();
			let size = Vector::new(rows, cols);
			let shape_indices = shape_indices
				.split_whitespace()
				.map(|i| i.parse().unwrap())
				.collect();
			Region {
				_size: size,
				_shape_indices: shape_indices,
			}
		})
		.collect()
}

fn _stamp(region: &mut Grid<bool>, shape: &Grid<bool>, offset: Vector) -> bool {
	if shape.iter().any(|(p, &block)| block && region[p + offset]) {
		return false;
	}
	for (p, &block) in shape {
		if block {
			region[p + offset] = true;
		}
	}
	true
}

pub fn part1() -> usize {
	let mut lines = input!().lines();
	let _shapes = parse_shapes(&mut lines);
	let _regions = parse_regions(lines);
	// TODO: Brute force: try every position and orientation of each of the
	// required shapes, short-circuiting if any configuration is valid.
	0
}

pub fn part2() -> usize {
	0
}
