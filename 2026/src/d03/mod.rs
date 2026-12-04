use aoc::{
	grid::{Point, Vector},
	input::{ParseGrid, input},
};

aoc::test::test_part!(test1, part1, 309);
aoc::test::test_part!(test2, part2, 1321);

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
	let grid = input!().parse_grid(|c| c == '#');
	let mut squares = 0;
	for (p1, tree) in grid.iter() {
		if !tree {
			continue;
		}
		for row in p1.row..grid.row_count() {
			let col_start = if row == p1.row { p1.col + 1 } else { 0 };
			for col in col_start..grid.col_count() {
				let p2 = Point::new(row, col);
				let offset = p2 - p1;
				let rotated = Vector::new(-offset.col, offset.row);
				let p3 = p2 + rotated;
				let p4 = p3 - offset;
				if let (Some(true), Some(true), Some(true)) =
					(grid.get(p2), grid.get(p3), grid.get(p4))
					&& p1 < p2 && p1 < p3
					&& p1 < p4
				{
					squares += 1;
				}
			}
		}
	}
	squares
}
