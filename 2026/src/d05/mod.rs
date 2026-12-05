use std::collections::HashSet;

use aoc::input;
use itertools::Itertools;

aoc::test::test_part!(test1, part1, 26802);
aoc::test::test_part!(test2, part2, 38501760);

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
	let buttons = parse_buttons();
	let mut values = HashSet::from([0]);
	let mut queue = vec![0];
	while let Some(n) = queue.pop() {
		for button in &buttons {
			let next = button.press(n);
			if next <= 9999 && values.insert(next) {
				queue.push(next);
			}
		}
	}
	values.into_iter().sum()
}

#[derive(Eq, PartialEq, Hash, Debug)]
enum Button {
	Append(usize),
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
		match self {
			Button::Append(n) => {
				let len = if *n == 0 { 1 } else { n.ilog10() + 1 };
				value * 10usize.pow(len) + n
			}
			Button::Multiply(n) => value * n,
			Button::Divide(n) => value / n,
			// TODO: Use math instead of string manipulation?
			Button::Replace { from, to } => {
				value.to_string().replace(from, to).parse().unwrap()
			}
			Button::Octal => octal(value),
			Button::Backspace => value / 10,
		}
	}
}

fn octal(mut decimal: usize) -> usize {
	let mut octal = 0;
	let mut len = 0;
	while decimal > 0 {
		octal += (decimal % 8) * 10usize.pow(len);
		len += 1;
		decimal /= 8;
	}
	octal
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
						Button::Append(word.parse().unwrap())
					}
				}
			}
		})
		.collect()
}
