use std::{cmp::Reverse, collections::BinaryHeap};

use anyhow::Result;
use nom::{
    IResult, Parser,
    character::complete::{line_ending, u16},
    multi::separated_list1,
};
use util::{Solution, chore, hasher::FxHashMap, parser};

struct Puzzle {
    counts: FxHashMap<u16, u8>,
}

impl Puzzle {
    fn parse_input(input: &str) -> IResult<&str, Vec<u16>> {
        separated_list1(line_ending, u16).parse_complete(input)
    }
}

impl Solution for Puzzle {
    fn parse<const E: bool>(input: &str) -> Result<Self> {
        let ids = parser::parse_input_str(input, Self::parse_input)?;
        let counts = ids.into_iter().fold(FxHashMap::default(), |mut cnt, id| {
            cnt.entry(id).and_modify(|v| *v += 1).or_insert(1);
            cnt
        });
        Ok(Self { counts })
    }

    fn part1(&self) -> String {
        self.counts
            .iter()
            .fold(BinaryHeap::new(), |mut top, (&id, &cnt)| {
                top.push((Reverse(cnt), id));
                if top.len() > 3 {
                    top.pop();
                }
                top
            })
            .into_iter()
            .map(|(_, id)| u64::from(id))
            .product::<u64>()
            .to_string()
    }

    fn part2(&self) -> String {
        self.counts
            .iter()
            .fold(BinaryHeap::new(), |mut top, (&id, &cnt)| {
                top.push((cnt, id));
                if top.len() > 3 {
                    top.pop();
                }
                top
            })
            .into_iter()
            .map(|(_, id)| u64::from(id))
            .product::<u64>()
            .to_string()
    }
}

// WARNING: DO NOT CHANGE THE LINE BELOW.
chore!(env!("CARGO_PKG_NAME"));
