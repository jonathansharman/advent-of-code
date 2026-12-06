use aoc::{graph::Graph, input};
use itertools::Itertools;

aoc::test::test_part!(test1, part1, 600);
aoc::test::test_part!(test2, part2, ?);

pub fn part1() -> usize {
	let mut graph: Graph<usize> = input!()
		.lines()
		.flat_map(|line| {
			let (light, neighbors) = line.split_once('-').unwrap();
			neighbors.split(',').map(move |neighbor| {
				(light.parse().unwrap(), neighbor.parse().unwrap(), 1)
			})
		})
		.collect();
	while graph.nodes().len() > 1 {
		let periphery = graph
			.nodes()
			.iter()
			.filter(|n| graph.edges_from(n).unwrap().len() < 4)
			.copied()
			.collect_vec();
		for node in periphery {
			graph.remove_node(&node);
		}
	}
	graph.into_nodes().into_iter().next().unwrap()
}

pub fn part2() -> usize {
	0
}
