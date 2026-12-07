use anyhow::Result;
use nom::{
    IResult, Parser,
    branch::alt,
    character::complete::{char, line_ending},
    combinator::value,
    multi::{fold_many1, separated_list1},
};
use num_bigint::BigUint;
use rayon::prelude::*;
use util::{Solution, chore, parser};

#[derive(Clone)]
struct Pattern {
    length: u32,
    bits: BigUint,
}

impl Pattern {
    /// Six characters, each encoded in one 6-bit lane.
    const WIDTH: u32 = 6;

    const fn new() -> Self {
        Self {
            length: 0,
            bits: BigUint::ZERO,
        }
    }

    fn push(&mut self, value: Option<u8>) {
        self.bits <<= Self::WIDTH;
        if let Some(v) = value {
            self.bits |= BigUint::ONE << v;
        }
        self.length += 1;
    }

    /// Every 6-bit lane of the pattern holds at most one set bit.
    fn is_valid(&self) -> bool {
        let mask = (BigUint::ONE << Self::WIDTH) - BigUint::ONE;
        let mut bits = self.bits.clone();
        while bits != BigUint::ZERO {
            let set = &bits & &mask;
            if set.count_ones() > 1 {
                return false;
            }
            bits >>= Self::WIDTH;
        }
        true
    }

    /// Fold the pattern into a seed of `length` characters: character `i`
    /// must land in lane `i % length`, so the seed is the OR of the pattern
    /// shifted right by every multiple of `length` characters. The shifts
    /// double each round (`length`, `2 * length`, `4 * length`, ...), so
    /// the whole pattern is folded in `ceil(log2(pattern_length / length))`
    /// rounds instead of `pattern_length / length` serial joins.
    fn fold(&self, length: u32) -> Self {
        let mask = (BigUint::ONE << (Self::WIDTH * length)) - BigUint::ONE;
        let mut seed = self.bits.clone();
        let mut distance = Self::WIDTH * length;
        while distance < self.length * Self::WIDTH {
            seed |= seed.clone() >> distance;
            distance <<= 1;
        }
        Self {
            length,
            bits: seed & mask,
        }
    }

    fn concat(&mut self, other: &Self) {
        self.length += other.length;
        self.bits <<= Self::WIDTH * other.length;
        self.bits |= &other.bits;
    }
}

struct Puzzle {
    patterns: Vec<Pattern>,
}

impl Puzzle {
    fn parse_pattern(input: &str) -> IResult<&str, Pattern> {
        fold_many1(
            alt((
                value(None, char('?')),
                value(Some(0), char('r')),
                value(Some(1), char('o')),
                value(Some(2), char('y')),
                value(Some(3), char('g')),
                value(Some(4), char('b')),
                value(Some(5), char('v')),
            )),
            Pattern::new,
            |mut pat, val| {
                pat.push(val);
                pat
            },
        )
        .parse_complete(input)
    }

    /// The shortest `length` for which folding every `length`-th character
    /// of the pattern into one lane never collides.
    fn shortest_common_seed(pattern: &Pattern) -> u32 {
        // The first seed whose fold is collision-free.
        (1..=pattern.length)
            .find(|&length| pattern.fold(length).is_valid())
            .unwrap_or_else(|| unreachable!("the pattern itself is always a valid seed"))
    }
}

impl Solution for Puzzle {
    fn parse<const E: bool>(input: &str) -> Result<Self> {
        let patterns =
            parser::parse_input_str(input, separated_list1(line_ending, Self::parse_pattern))?;
        Ok(Self { patterns })
    }

    fn part1(&self) -> String {
        self.patterns
            .par_iter()
            .map(Self::shortest_common_seed)
            .sum::<u32>()
            .to_string()
    }

    fn part2(&self) -> String {
        let pattern = self.patterns.iter().fold(Pattern::new(), |mut pat, p| {
            pat.concat(p);
            pat
        });
        Self::shortest_common_seed(&pattern).to_string()
    }
}

// WARNING: DO NOT CHANGE THE LINE BELOW.
chore!(env!("CARGO_PKG_NAME"));
