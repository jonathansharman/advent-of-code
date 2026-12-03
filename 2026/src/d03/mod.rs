use aoc::{
	grid::Point,
	input::{ParseGrid, input},
};

aoc::test::test_part!(test1, part1, 309);
aoc::test::test_part!(test2, part2, ?);

pub fn part1() -> usize {
	let grid = input!().parse_grid(|c| c == '#');
	let mut squares = 0;
	for (ul, tree) in grid.iter() {
		if !tree {
			continue;
		}
		for row in ul.row + 1..grid.row_count() {
			let dl = Point::new(row, ul.col);
			if grid[dl] {
				let col = ul.col + row - ul.row;
				let ur = Point::new(ul.row, col);
				let lr = Point::new(row, col);
				if grid.get(ur) == Some(&true) && grid.get(lr) == Some(&true) {
					squares += 1;
				}
			}
		}
	}
	squares
}

pub fn part2() -> usize {
	0
}
