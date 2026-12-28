use std::fmt::{Debug, Write};

use aoc::{
	grid::{CARDINALS, EAST, Grid, NORTH, Point, SOUTH, Vector, WEST},
	input::{ParseGrid, input},
};

aoc::test::test_part!(test1, part1, ?); // 7906956845 is too low. :(
aoc::test::test_part!(test2, part2, ?);

pub fn part1() -> usize {
	let mut board = Board::parse();
	board.deduce();
	println!("{board:?}");
	board.print_time()
}

pub fn part2() -> usize {
	0
}

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
enum State {
	Open,
	Closed,
	Unknown,
}

const U: usize = 0;
const D: usize = 1;
const L: usize = 2;
const R: usize = 3;

#[derive(PartialEq, Eq, Clone, Copy)]
struct Tile([State; 4]);

const WALL: Tile = Tile([State::Closed; 4]);
const DAMAGED: Tile = Tile([State::Unknown; 4]);
const UD: Tile = Tile([State::Open, State::Open, State::Closed, State::Closed]);
const LR: Tile = Tile([State::Closed, State::Closed, State::Open, State::Open]);
const DR: Tile = Tile([State::Closed, State::Open, State::Closed, State::Open]);
const DL: Tile = Tile([State::Closed, State::Open, State::Open, State::Closed]);
const UR: Tile = Tile([State::Open, State::Closed, State::Closed, State::Open]);
const UL: Tile = Tile([State::Open, State::Closed, State::Open, State::Closed]);

impl Debug for Tile {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		let c = match *self {
			WALL => '#',
			UD => '|',
			LR => '-',
			DR => 'F',
			DL => '7',
			UR => 'L',
			UL => 'J',
			_ => '.',
		};
		f.write_char(c)
	}
}

impl Tile {
	fn known(&self) -> bool {
		self.0.iter().all(|state| *state != State::Unknown)
	}

	fn deduce(&mut self) {
		let count = |state| self.0.iter().filter(|&&s| s == state).count();
		let deduced = match count(State::Unknown) {
			1 => {
				if count(State::Open) < 2 {
					State::Open
				} else {
					State::Closed
				}
			}
			2 => match count(State::Open) {
				0 => State::Open,
				2 => State::Closed,
				_ => return,
			},
			_ => return,
		};
		self.0 = self.0.map(|state| {
			if state == State::Unknown {
				deduced
			} else {
				state
			}
		})
	}

	fn print_time(&self) -> usize {
		match *self {
			UD => 2,
			LR => 3,
			DR => 5,
			DL => 7,
			UR => 11,
			UL => 13,
			_ => 0,
		}
	}
}

struct Board {
	tiles: Grid<Tile>,
}

impl Debug for Board {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		self.tiles.fmt(f)
	}
}

impl Board {
	fn parse() -> Board {
		Board {
			tiles: input!().parse_grid(|c| match c {
				'#' => WALL,
				'.' => DAMAGED,
				'|' => UD,
				'-' => LR,
				'F' => DR,
				'7' => DL,
				'L' => UR,
				'J' => UL,
				_ => panic!("invalid tile"),
			}),
		}
	}

	fn deduce(&mut self) {
		let Vector {
			row: rows,
			col: cols,
		} = self.tiles.size();
		self.tiles[(0, 0).into()] = DR;
		self.tiles[(rows - 1, 0).into()] = UR;
		self.tiles[(0, cols - 1).into()] = DL;
		self.tiles[(rows - 1, cols - 1).into()] = UL;

		let mut queue = Vec::new();
		for (coords, _) in self.tiles.iter() {
			queue.push(coords);
		}

		while let Some(coords) = queue.pop() {
			if !self.tiles.contains_coords(coords) {
				continue;
			}
			let initial = self.tiles[coords];
			if initial.known() {
				continue;
			}

			let mut resolve = |direction: Vector, to: usize, from: usize| {
				self.tiles[coords].0[to] =
					if let Some(neighbor) = self.tiles.get(coords + direction) {
						if self.tiles[coords].0[to] != State::Unknown
							|| neighbor.0[from] == State::Unknown
						{
							return;
						}
						neighbor.0[from]
					} else {
						State::Closed
					}
			};
			resolve(NORTH, U, D);
			resolve(SOUTH, D, U);
			resolve(EAST, R, L);
			resolve(WEST, L, R);

			self.tiles[coords].deduce();

			if self.tiles[coords] != initial {
				queue.extend(CARDINALS.into_iter().map(|v| v + coords));
			}
		}
	}

	fn print_time(&self) -> usize {
		self.tiles
			.iter()
			.map(|(Point { row, col }, tile)| {
				let factor = 1 + row as usize + 1000 * col as usize;
				factor * tile.print_time()
			})
			.sum()
	}
}
