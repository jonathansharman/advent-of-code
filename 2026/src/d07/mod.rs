use std::collections::HashMap;

use aoc::{
	input,
	vector::{Point, Vector},
};

aoc::test::test_part!(test1, part1, "17517,15487");
aoc::test::test_part!(test2, part2, ?);

pub fn part1() -> String {
	let instructions = parse_instructions();
	let mut cache = HashMap::new();
	let point = get("SHOVEL", &instructions, &mut cache);
	format!("{},{}", point.x, point.y)
}

pub fn part2() -> usize {
	0
}

enum Instruction {
	At(Point),
	From { offset: Vector, reference: String },
	Between { a: String, b: String },
}

fn parse_instructions() -> HashMap<String, Instruction> {
	input!()
		.lines()
		.map(|line| {
			let (location, predicate) = line.split_once(" is ").unwrap();
			let location = location.to_owned();
			let instruction = if let Some(between) =
				predicate.strip_prefix("between ")
			{
				let (a, b) = between.split_once(" and ").unwrap();
				Instruction::Between {
					a: a.to_owned(),
					b: b.to_owned(),
				}
			} else if let Some(at) = predicate.strip_prefix("at ") {
				let (x, y) = at.split_once(',').unwrap();
				Instruction::At(Point::new(
					x.parse().unwrap(),
					y.parse().unwrap(),
				))
			} else {
				let (offset, reference) =
					predicate.split_once(" from ").unwrap();
				let (x, y) = offset.split_once(",").unwrap();
				Instruction::From {
					offset: Vector::new(x.parse().unwrap(), y.parse().unwrap()),
					reference: reference.to_owned(),
				}
			};
			(location, instruction)
		})
		.collect()
}

fn get(
	location: &str,
	instructions: &HashMap<String, Instruction>,
	cache: &mut HashMap<String, Point>,
) -> Point {
	let instruction = &instructions[location];
	if let Some(&point) = cache.get(location) {
		return point;
	}
	let point = match instruction {
		Instruction::At(point) => *point,
		Instruction::From { offset, reference } => {
			get(reference, instructions, cache) + *offset
		}
		Instruction::Between { a, b } => {
			let a = get(a, instructions, cache);
			let b = get(b, instructions, cache);
			a + (b - a) / 2
		}
	};
	cache.insert(location.to_owned(), point);
	point
}
