use std::collections::{HashMap, HashSet, VecDeque};

use aoc::{graph::Graph, grid::Point, input};
use itertools::Itertools;

// Allow CRLF endings and one optional blank trailing line.
const IS_EXAMPLE: bool = input!().len() <= 45;

const REFERENCE_COORDS: [Point; 3] = if IS_EXAMPLE {
	[Point::new(11, 20), Point::new(10, 22), Point::new(12, 20)]
} else {
	[Point::new(47, 30), Point::new(29, 59), Point::new(56, 35)]
};

const TARGET: usize = if IS_EXAMPLE { 7 } else { 2026 };

aoc::test::test_part!(test1, part1, 600);
aoc::test::test_part!(test2, part2, if IS_EXAMPLE { "12,22" } else { "44,52" });

pub fn part1() -> usize {
	let mut graph = parse_graph();
	while graph.nodes().len() > 1 {
		let periphery = nodes_of_degree(&graph, |n| n < 4).collect_vec();
		for node in periphery {
			graph.remove_node(&node);
		}
	}
	graph.into_nodes().into_iter().next().unwrap()
}

pub fn part2() -> String {
	let graph = parse_graph();
	let mut coords = HashMap::new();

	// Pick an arbitrary corner to put at (0, 0).
	let corner = nodes_of_degree(&graph, |n| n == 2).next().unwrap();
	coords.insert(corner, Point::new(0, 0));

	// Follow each neighbor along its edge, up to the next corner.
	let mut trace = |mut n: usize, get_coords: fn(i64) -> Point| {
		for i in 1.. {
			n = *graph
				.edges_from(&n)
				.unwrap()
				.keys()
				.find(|neighbor| {
					graph.edges_from(neighbor).unwrap().len() <= 3
						&& !coords.contains_key(*neighbor)
				})
				.unwrap();
			coords.insert(n, get_coords(i));
			if graph.edges_from(&n).unwrap().len() == 2 {
				break;
			}
		}
	};
	trace(corner, |i| Point::new(i, 0));
	trace(corner, |i| Point::new(0, i));

	// Fill in the remaining coordinates starting from c1.
	let mut queue = VecDeque::from([corner]);
	let mut visited = HashSet::new();
	while let Some(n) = queue.pop_front() {
		if !visited.insert(n) {
			continue;
		}
		// Enqueue this node's unvisited neighbors. Pushing to the end of the
		// queue ensures breadth-first traversal, such that by the time we visit
		// any unresolved node, its upper and left neighbors have been resolved.
		queue.extend(
			graph
				.edges_from(&n)
				.unwrap()
				.keys()
				.filter(|neighbor| !visited.contains(*neighbor)),
		);
		if coords.contains_key(&n) {
			continue;
		}
		let inferred = graph
			.edges_from(&n)
			.unwrap()
			.keys()
			.flat_map(|neighbor| coords.get(neighbor).copied())
			.reduce(|p1, p2| {
				// This is max (and not min) because we always fill low-to-high.
				Point::new(p1.row.max(p2.row), p1.col.max(p2.col))
			})
			.unwrap();
		coords.insert(n, inferred);
	}

	// Translate the relevant coordinates so that the first point is correct.
	let origin = REFERENCE_COORDS[0];
	let v1 = origin - coords[&1];
	let nodes = [1, 2, 3, TARGET];
	for n in nodes {
		*coords.get_mut(&n).unwrap() += v1;
	}

	// Rotate/flip around the first point until all relevant points are correct.
	let valid = |coords: &mut HashMap<_, _>| {
		REFERENCE_COORDS
			.iter()
			.enumerate()
			.all(|(i, &reference)| reference == coords[&(i + 1)])
	};
	let rotate = |coords: &mut HashMap<_, Point>| {
		for n in nodes {
			let p = coords.get_mut(&n).unwrap();
			*p -= origin - Point::zero();
			(p.row, p.col) = (-p.col, p.row);
			*p += origin - Point::zero();
		}
	};
	let get_answer = |coords: &HashMap<usize, Point>| {
		let Point { row, col } = coords[&TARGET];
		format!("{row},{col}")
	};
	for _ in 0..4 {
		if valid(&mut coords) {
			return get_answer(&coords);
		}
		rotate(&mut coords);
	}
	// Flip and try again.
	for n in nodes {
		let p = coords.get_mut(&n).unwrap();
		p.row = 2 * origin.row - p.row;
	}
	for _ in 0..4 {
		if valid(&mut coords) {
			return get_answer(&coords);
		}
		rotate(&mut coords);
	}

	panic!("no solution")
}

/// Nodes of `graph` for which `degree_filter` returns `true` when passed each
/// node's degree.
fn nodes_of_degree(
	graph: &Graph<usize>,
	degree_filter: fn(usize) -> bool,
) -> impl Iterator<Item = usize> {
	graph
		.nodes()
		.iter()
		.filter(move |n| degree_filter(graph.edges_from(n).unwrap().len()))
		.copied()
}

fn parse_graph() -> Graph<usize> {
	input!()
		.lines()
		.flat_map(|line| {
			let (light, neighbors) = line.split_once('-').unwrap();
			neighbors.split(',').map(move |neighbor| {
				(light.parse().unwrap(), neighbor.parse().unwrap(), 1)
			})
		})
		.collect()
}
