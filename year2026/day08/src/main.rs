use anyhow::Result;
use nom::{
    IResult, Parser,
    bytes::complete::tag,
    character::complete::{alpha1, line_ending, usize},
    combinator::map,
    sequence::preceded,
};
use util::{Solution, chore, parser};

struct Puzzle {
    seed: Vec<char>,
    start: usize,
    length: usize,
}

impl Puzzle {
    fn parse_situation(input: &str) -> IResult<&str, (Vec<char>, usize, usize)> {
        (
            map(preceded(tag("Seed: "), alpha1), |s: &str| {
                s.chars().collect()
            }),
            preceded((line_ending, tag("Password start: ")), usize),
            preceded((line_ending, tag("Password length: ")), usize),
        )
            .parse_complete(input)
    }

    /// Trace the source of the character at `index` in the final password back
    /// to the seed.
    ///
    /// Each step `k` would start from sequence length `L(k) = n + (k - 1) * k /
    /// 2` and end at length `L(k+1) = n + k * (k + 1) / 2` (extend `k` steps).
    /// And the source of `p` would be `2 * k - 2 - (p - L(k))`.
    ///
    /// Assuming index `p` gets written at step `k`, then we would have:
    /// - `p ∈ [n + (k - 1) * k / 2, n + k * (k + 1) / 2)`
    /// - `⇒ (sqrt(8 * (p - n) + 1) + 1) / 2 ∈ [k, k + 1)`
    ///
    /// Which means that `k = floor((sqrt(8 * (p - n) + 1) + 1) / 2)`.
    fn get(&self, mut index: usize) -> char {
        let n = self.seed.len();
        while index >= n {
            let k = (8 * (index - n) + 1).isqrt().div_ceil(2);
            index = 2 * k - 2 - (index - n - (k - 1) * k / 2);
        }
        self.seed[index]
    }
}

impl Solution for Puzzle {
    fn parse<const E: bool>(input: &str) -> Result<Self> {
        let (seed, start, length) = parser::parse_input_str(input, Self::parse_situation)?;
        Ok(Self {
            seed,
            start,
            length,
        })
    }

    fn part1(&self) -> String {
        (self.start - 1..self.start - 1 + self.length)
            .map(|idx| self.get(idx))
            .collect()
    }

    fn part2(&self) -> String {
        let start = self.start + 100_000_000_000_000;
        (start - 1..start - 1 + self.length)
            .map(|idx| self.get(idx))
            .collect()
    }
}

// WARNING: DO NOT CHANGE THE LINE BELOW.
chore!(env!("CARGO_PKG_NAME"));
