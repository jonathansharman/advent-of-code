use aoc::input;
use itertools::Itertools;

aoc::test::test_part!(test1, part1, 26802);
aoc::test::test_part!(test2, part2, ?);

pub fn part1() -> usize {
	let buttons = parse_buttons();
	buttons
		.iter()
		.cartesian_product(buttons.iter())
		.cartesian_product(buttons.iter())
		.map(|((b1, b2), b3)| b3.press(b2.press(b1.press(0))))
		.unique()
		.sum()
}

pub fn part2() -> usize {
	0
}

#[derive(Eq, PartialEq, Hash, Debug)]
enum Button {
	Append(String),
	Multiply(usize),
	Divide(usize),
	Replace {
		from: &'static str,
		to: &'static str,
	},
	Octal,
	Backspace,
}

impl Button {
	fn press(&self, value: usize) -> usize {
		// TODO: Use math instead of string manipulation for all cases.
		match self {
			Button::Append(n) => format!("{value}{n}").parse().unwrap(),
			Button::Multiply(n) => value * n,
			Button::Divide(n) => value / n,
			Button::Replace { from, to } => {
				format!("{value}").replace(from, to).parse().unwrap()
			}
			Button::Octal => format!("{value:o}").parse().unwrap(),
			Button::Backspace => value / 10,
		}
	}
}

fn parse_buttons() -> Vec<Button> {
	input!()
		.split_whitespace()
		.map(|word| {
			let word = word.trim_prefix('[').trim_suffix(']');
			match word.chars().next().unwrap() {
				'o' => Button::Octal,
				'b' => Button::Backspace,
				'*' => Button::Multiply(word.trim_prefix('*').parse().unwrap()),
				'/' => Button::Divide(word.trim_prefix('/').parse().unwrap()),
				_ => {
					if let Some((from, to)) = word.split_once("->") {
						Button::Replace { from, to }
					} else {
						Button::Append(word.to_owned())
					}
				}
			}
		})
		.collect()
}
