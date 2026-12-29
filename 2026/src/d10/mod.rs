use aoc::input::{ParseGrid, input};
use itertools::Itertools;

aoc::test::test_part!(test1, part1, 38849740800);
aoc::test::test_part!(test2, part2, ?);

pub fn part1() -> usize {
	let input = input!();
	let pattern = if input.contains('\r') {
		"\r\n\r\n"
	} else {
		"\n\n"
	};
	input
		.split(pattern)
		.map(|region| {
			let region = region.parse_grid(|c| match c {
				'.' => Tile::Path,
				'@' => Tile::Robot,
				'S' => Tile::Shelter,
				_ => Tile::Crystal,
			});
			let shelters = region
				.iter()
				.filter_map(|(coords, tile)| {
					(*tile == Tile::Shelter).then_some(coords)
				})
				.collect_vec();
			region
				.iter()
				.filter(|&(_, tile)| *tile == Tile::Robot)
				.map(|(coords, _)| {
					shelters
						.iter()
						.find_map(|shelter| {
							region.bfs_four(coords, *shelter, |coords| {
								region[coords] == Tile::Crystal
							})
						})
						.unwrap()
				})
				.sum::<usize>()
		})
		.product()
}

pub fn part2() -> usize {
	0
}

#[derive(PartialEq, Eq)]
enum Tile {
	Path,
	Crystal,
	Robot,
	Shelter,
}
