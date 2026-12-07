use anyhow::Result;
use itertools::Itertools;
use nom::{
    IResult, Parser,
    character::complete::{char, line_ending},
    combinator::{map, opt},
    multi::{many0, many0_count, many1, separated_list1},
    sequence::terminated,
};
use util::{Solution, chore, hasher::FxHashSet, parser, vector::Vector2D};

struct Puzzle {
    trees: FxHashSet<Vector2D<u8>>,
}

impl Puzzle {
    fn parse_grid_row(input: &str) -> IResult<&str, Vec<u8>> {
        map(
            terminated(
                many0(terminated(many0_count(char('.')), char('#'))),
                opt(many1(char('.'))),
            ),
            |spacings| {
                spacings
                    .into_iter()
                    .scan(0, |last, spacing| {
                        *last += spacing + 1;
                        #[allow(
                            clippy::cast_possible_truncation,
                            reason = "u8 is sufficient for the problem constraints"
                        )]
                        Some((*last - 1) as u8)
                    })
                    .collect()
            },
        )
        .parse_complete(input)
    }
}

impl Solution for Puzzle {
    fn parse<const E: bool>(input: &str) -> Result<Self> {
        let trees =
            parser::parse_input_str(input, separated_list1(line_ending, Self::parse_grid_row))?
                .into_iter()
                .enumerate()
                .flat_map(|(row, cols)| {
                    #[allow(
                        clippy::cast_possible_truncation,
                        reason = "u8 is sufficient for the problem constraints"
                    )]
                    cols.into_iter()
                        .map(|col| Vector2D::new(row as u8, col))
                        .collect::<Vec<_>>()
                })
                .collect::<FxHashSet<_>>();
        Ok(Self { trees })
    }

    fn part1(&self) -> String {
        self.trees
            .iter()
            .array_combinations()
            .filter(|[a, b]| {
                // Not square or is the other diagonal
                if a.x.abs_diff(b.x) != a.y.abs_diff(b.y) || (a.x < b.x) ^ (a.y < b.y) {
                    return false;
                }
                let c = Vector2D::new(a.x, b.y);
                let d = Vector2D::new(b.x, a.y);
                self.trees.contains(&c) && self.trees.contains(&d)
            })
            .count()
            .to_string()
    }

    fn part2(&self) -> String {
        self.trees
            .iter()
            .array_combinations()
            .filter(|&[&a, &b]| {
                let a = a.mapv(u16::from);
                let b = b.mapv(u16::from);
                // Only consider one diagonal
                if a.y == b.y || a.x != b.x && (a.x < b.x) ^ (a.y < b.y) {
                    return false;
                }
                let origin = a + b;
                let delta = a.op(b, |(v1, v2)| {
                    v1.checked_signed_diff(v2)
                        .unwrap_or_else(|| unreachable!("diff of u8 can always fit into i16"))
                });
                // Cannot form a square if not both x and y are even or odd
                if delta.x % 2 != delta.y % 2 {
                    return false;
                }
                let delta = Vector2D::new(-delta.y, delta.x);
                let c = origin.op(delta, |(v1, v2)| v1.wrapping_add_signed(v2) / 2);
                let d = origin.op(delta, |(v1, v2)| v1.wrapping_sub_signed(v2) / 2);
                // Points must be within bounds of u8, otherwise they cannot
                // exist in the set
                if c.x > 255 || c.y > 255 || d.x > 255 || d.y > 255 {
                    return false;
                }
                #[allow(
                    clippy::cast_possible_truncation,
                    reason = "already checked that the values are within bounds of u8"
                )]
                let (c, d) = (c.mapv(|v| v as u8), d.mapv(|v| v as u8));
                self.trees.contains(&c) && self.trees.contains(&d)
            })
            .count()
            .to_string()
    }
}

// WARNING: DO NOT CHANGE THE LINE BELOW.
chore!(env!("CARGO_PKG_NAME"));
