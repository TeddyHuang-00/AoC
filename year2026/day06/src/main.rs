use std::{collections::VecDeque, iter::repeat_n};

use anyhow::Result;
use itertools::Itertools;
use nom::{
    IResult, Parser,
    character::complete::{char, line_ending, u16},
    multi::separated_list1,
    sequence::separated_pair,
};
use util::{Solution, chore, hasher::FxHashMap, parser, vector::Vector2D};

struct Puzzle {
    n: u16,
    coords: FxHashMap<u16, Vector2D<u16>>,
    pins: Vec<(u16, Vector2D<u16>)>,
    target: u16,
}

impl Puzzle {
    fn parse_connection(input: &str) -> IResult<&str, (u16, Vec<u16>)> {
        separated_pair(u16, char('-'), separated_list1(char(','), u16)).parse_complete(input)
    }

    fn pack_neighbors(neighbors: Vec<u16>) -> u64 {
        assert!(neighbors.len() <= 4, "Too many neighbors to pack into u64");
        neighbors
            .into_iter()
            .fold(0, |acc, neighbor| (acc << 16) | u64::from(neighbor))
    }

    const fn unpack_neighbors(neighbor_pack: u64) -> [u16; 4] {
        [
            (neighbor_pack & 0xffff) as u16,
            ((neighbor_pack >> 16) & 0xffff) as u16,
            ((neighbor_pack >> 32) & 0xffff) as u16,
            ((neighbor_pack >> 48) & 0xffff) as u16,
        ]
    }

    /// BFS from `start`, returning distance to every reachable light.
    fn distances(neighbors: &FxHashMap<u16, u64>, start: u16) -> FxHashMap<u16, u16> {
        let mut dist = FxHashMap::from_iter([(start, 0)]);
        let mut queue = VecDeque::from_iter([start]);
        while let Some(node) = queue.pop_front() {
            let d = dist[&node];
            for &neighbor in &Self::unpack_neighbors(neighbors[&node]) {
                if neighbor != 0 && !dist.contains_key(&neighbor) {
                    dist.insert(neighbor, d + 1);
                    queue.push_back(neighbor);
                }
            }
        }
        dist
    }

    /// Compute (row, col) for every light using two BFS from adjacent corners.
    ///
    /// In an n×n grid, corners are the only lights with exactly 2 neighbors.
    /// Pick one corner as origin (0, 0), and an adjacent corner as (0, n-1).
    /// A light at (r, c) is r + c steps from origin and r + (n-1-c) steps from
    /// the side corner, so:
    ///   row = (`d_origin` + `d_side` - (n-1)) / 2
    ///   col = (`d_origin` - `d_side` + (n-1)) / 2
    fn layout(neighbors: FxHashMap<u16, u64>) -> (u16, FxHashMap<u16, Vector2D<u16>>) {
        let corners: Vec<_> = neighbors
            .iter()
            .filter(|&(_, &pack)| pack <= 0xffff_ffff)
            .map(|(&id, _)| id)
            .collect();
        assert_eq!(corners.len(), 4, "Expected 4 corners in the grid");

        let origin = corners[0];
        let d_origin = Self::distances(&neighbors, origin);

        // Find the corner adjacent to origin (distance n-1 from it).
        let side = corners
            .iter()
            .copied()
            .filter(|&c| c != origin)
            .min_by_key(|c| d_origin[c])
            .unwrap_or_else(|| unreachable!("Must exist another corner"));
        let n_minus_1 = d_origin[&side];
        let d_side = Self::distances(&neighbors, side);

        let layout = neighbors
            .into_keys()
            .map(|id| {
                let d_o = d_origin[&id];
                let d_s = d_side[&id];
                let row = (d_o + d_s - n_minus_1) / 2;
                let col = (d_o + n_minus_1 - d_s) / 2;
                (id, Vector2D::new(row, col))
            })
            .collect();

        (n_minus_1 + 1, layout)
    }

    const fn orient(&self, mut coord: Vector2D<u16>, controls: [bool; 3]) -> Vector2D<u16> {
        if controls[0] {
            coord.x = self.n - coord.x;
        }
        if controls[1] {
            coord.y = self.n - coord.y;
        }
        if controls[2] {
            std::mem::swap(&mut coord.x, &mut coord.y);
        }
        coord
    }

    /// Determine the one of all 8 orientations (flip x, flip y, swap axes)
    /// which maps the layout so that the pinned lights land on their given
    /// coordinates
    fn place(&self) -> ([bool; 3], Vector2D<i16>) {
        for flags in repeat_n([false, true], 3).multi_cartesian_product() {
            let controls = flags
                .try_into()
                .unwrap_or_else(|_| unreachable!("Should have exactly 3 boolean"));
            let o1 = self.orient(self.coords[&self.pins[0].0], controls);
            let dr = self.pins[0]
                .1
                .x
                .checked_signed_diff(o1.x)
                .unwrap_or_else(|| unreachable!("Values should fit into i16"));
            let dc = self.pins[0]
                .1
                .y
                .checked_signed_diff(o1.y)
                .unwrap_or_else(|| unreachable!("Values should fit into i16"));

            if self.pins.iter().skip(1).all(|&(id, target)| {
                let o = self.orient(self.coords[&id], controls);
                o.x.wrapping_add_signed(dr) == target.x && o.y.wrapping_add_signed(dc) == target.y
            }) {
                return (controls, Vector2D::new(dr, dc));
            }
        }

        panic!("No orientation found that satisfies the pin constraints");
    }
}

impl Solution for Puzzle {
    fn parse<const E: bool>(input: &str) -> Result<Self> {
        let edges =
            parser::parse_input_str(input, separated_list1(line_ending, Self::parse_connection))?;
        let mut neighbors = FxHashMap::default();
        for (node, neighbor_list) in edges {
            neighbors
                .entry(node)
                .and_modify(|list: &mut Vec<_>| list.extend_from_slice(&neighbor_list))
                .or_insert_with(|| neighbor_list.clone());
            for neighbor in neighbor_list {
                neighbors
                    .entry(neighbor)
                    .and_modify(|list: &mut Vec<_>| list.push(node))
                    .or_insert_with(|| vec![node]);
            }
        }
        let neighbors = neighbors
            .into_iter()
            .map(|(node, neighbor_list)| (node, Self::pack_neighbors(neighbor_list)))
            .collect();
        let (n, coords) = Self::layout(neighbors);
        let (pins, target) = if E {
            (
                vec![
                    (1, Vector2D::new(11, 20)),
                    (2, Vector2D::new(10, 22)),
                    (3, Vector2D::new(12, 20)),
                ],
                7,
            )
        } else {
            (
                vec![
                    (1, Vector2D::new(47, 30)),
                    (2, Vector2D::new(29, 59)),
                    (3, Vector2D::new(56, 35)),
                ],
                2026,
            )
        };
        Ok(Self {
            n,
            coords,
            pins,
            target,
        })
    }

    fn part1(&self) -> String {
        let mid = self.n / 2;
        let (&id, _) = self
            .coords
            .iter()
            .find(|&(_, &coord)| coord.x == mid && coord.y == mid)
            .unwrap_or_else(|| unreachable!("Must be one light at the center"));
        id.to_string()
    }

    fn part2(&self) -> String {
        let (controls, offset) = self.place();
        let coord = self
            .orient(self.coords[&self.target], controls)
            .op(offset, |(v, dv)| v.wrapping_add_signed(dv));
        format!("{},{}", coord.x, coord.y)
    }
}

// WARNING: DO NOT CHANGE THE LINE BELOW.
chore!(env!("CARGO_PKG_NAME"));
