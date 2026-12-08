use std::cmp::Ordering;

use anyhow::Result;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{alpha1, char, i32, line_ending},
    combinator::map,
    multi::separated_list1,
    sequence::{preceded, separated_pair},
};
use util::{Solution, chore, fraction::Fraction, hasher::FxHashMap, parser, vector::Vector2D};

#[derive(Clone, Copy)]
enum Instruction<T> {
    Absolute { coord: Vector2D<i32> },
    Relative { anchor: T, offset: Vector2D<i32> },
    Between { start: T, end: T },
}

type Frac = Fraction<i64>;

/// One equation of the linear system, kept sparse:
/// `entries` are `(column, coefficient)` pairs sorted by column with no zero
/// coefficients; `rhs` is the right-hand side.
#[derive(Clone)]
struct SparseCoeff(Vec<(usize, Frac)>);

impl SparseCoeff {
    fn new(mut entries: Vec<(usize, Frac)>) -> Self {
        entries.sort_unstable_by_key(|&(col, _)| col);
        Self(entries)
    }

    /// Coefficient of `col`, if the row contains it at all.
    fn coeff_at(&self, col: usize) -> Option<Frac> {
        self.0
            .binary_search_by_key(&col, |&(c, _)| c)
            .ok()
            .map(|i| self.0[i].1)
    }

    /// Multiply the whole row, right-hand side included, by `scale`.
    fn scale(&mut self, scale: Frac) {
        for (_, frac) in &mut self.0 {
            *frac *= scale;
        }
    }

    /// `self -= factor * pivot`, merging both rows so the result stays
    /// sorted and zero-free.
    fn eliminate(&mut self, pivot: &Self, factor: Frac) {
        let mut merged = Vec::with_capacity(self.0.len() + pivot.0.len());
        let (mut this, mut other) = (self.0.iter().peekable(), pivot.0.iter().peekable());
        while this.peek().is_some() || other.peek().is_some() {
            match (this.peek(), other.peek()) {
                (Some(&&(c1, v1)), Some(&&(c2, v2))) => match c1.cmp(&c2) {
                    Ordering::Less => {
                        merged.push((c1, v1));
                        this.next();
                    }
                    Ordering::Greater => {
                        merged.push((c2, -factor * v2));
                        other.next();
                    }
                    Ordering::Equal => {
                        let v = v1 - factor * v2;
                        if !v.is_zero() {
                            merged.push((c1, v));
                        }
                        this.next();
                        other.next();
                    }
                },
                (Some(_), None) => {
                    merged.extend(this.by_ref());
                }
                (None, Some(_)) => {
                    merged.extend(other.by_ref().map(|&(c, v)| (c, -factor * v)));
                }
                (None, None) => break,
            }
        }
        self.0 = merged;
    }
}

struct LinearSystem {
    system: Vec<(usize, Vector2D<Frac>)>,
    pivots: Vec<Option<usize>>,
}

impl LinearSystem {
    /// Sparse Gauss–Jordan elimination over exact rationals.
    ///
    /// Reduces the system to reduced row echelon form, remembering which row
    /// pivots on each column, and returns the value of variable `target`. Once
    /// a row has pivoted it is never pivoted on again, which keeps earlier
    /// pivot columns intact. The puzzle guarantees the target is uniquely
    /// determined: its pivot row must end up with the target as the only
    /// non-zero coefficient, and that row's right-hand side is the answer.
    fn gauss_jordan(num_vars: usize, mut system: Vec<(SparseCoeff, Vector2D<Frac>)>) -> Self {
        let num_rows = system.len();
        let mut pivots = vec![None; num_rows];

        for col in 0..num_vars {
            // Partial pivoting: largest magnitude among rows not pivoted yet.
            let mut pivot_row = None;
            let mut pivot_val = Frac::zero();
            for r in (0..num_rows).filter(|&r| pivots[r].is_none()) {
                if let Some(v) = system[r].0.coeff_at(col)
                    && (pivot_row.is_none() || v > pivot_val)
                {
                    pivot_row = Some(r);
                    pivot_val = v;
                }
            }
            let Some(pivot_row) = pivot_row else {
                // no pivot in this column: free variable
                continue;
            };

            pivots[pivot_row] = Some(col);
            system[pivot_row].0.scale(Frac::one() / pivot_val);
            system[pivot_row].1 /= pivot_val;

            // Eliminate this column from every other row that still contains
            // it.
            let (head, tail) = system.split_at_mut(pivot_row);
            let (pivot, rest) = tail.split_at_mut(1);
            let pivot = &pivot[0];
            for (coeff, constant) in head.iter_mut().chain(rest.iter_mut()) {
                if let Some(factor) = coeff.coeff_at(col) {
                    coeff.eliminate(&pivot.0, factor);
                    *constant -= pivot.1 * factor;
                }
            }
        }

        let system = system
            .into_iter()
            .map(|(coeff, rhs)| (coeff.0.len(), rhs))
            .collect();

        Self { system, pivots }
    }

    fn find_pivot(&self, target: usize) -> Vector2D<i64> {
        let Some(&(non_zero, rhs)) = self
            .pivots
            .iter()
            .position(|&col| col == Some(target))
            .map(|row| &self.system[row])
        else {
            panic!("Target variable {target} was never pivoted on");
        };
        assert!(
            non_zero == 1,
            "Target variable {target} is not uniquely determined: its row has {non_zero} non-zero coefficients"
        );
        assert!(
            !(rhs.x.den != 1 || rhs.y.den != 1),
            "Target variable {target} is not integral: ({}, {})",
            rhs.x,
            rhs.y
        );

        rhs.mapv(|frac| frac.num)
    }
}

struct Puzzle {
    system: LinearSystem,
}

impl Puzzle {
    fn parse_coordinate(input: &str) -> IResult<&str, Vector2D<i32>> {
        map(separated_pair(i32, char(','), i32), |(x, y)| {
            Vector2D::new(x, y)
        })
        .parse_complete(input)
    }

    fn parse_instruction(input: &str) -> IResult<&str, (&str, Instruction<&str>)> {
        separated_pair(
            alpha1,
            tag(" is "),
            alt((
                map(preceded(tag("at "), Self::parse_coordinate), |coord| {
                    Instruction::Absolute { coord }
                }),
                map(
                    separated_pair(Self::parse_coordinate, tag(" from "), alpha1),
                    |(offset, anchor)| Instruction::Relative { anchor, offset },
                ),
                map(
                    preceded(
                        tag("between "),
                        separated_pair(alpha1, tag(" and "), alpha1),
                    ),
                    |(start, end)| Instruction::Between { start, end },
                ),
            )),
        )
        .parse_complete(input)
    }
}

impl Solution for Puzzle {
    fn parse<const E: bool>(input: &'static str) -> Result<Self> {
        let raw =
            parser::parse_input_str(input, separated_list1(line_ending, Self::parse_instruction))?;
        let mut names = FxHashMap::from_iter([("SHOVEL", 0), ("X", 1)]);
        let get_or_set = |all: &mut FxHashMap<&str, u16>, name: &'static str| {
            let len = all.len();
            #[allow(clippy::cast_possible_truncation)]
            let id = all.entry(name).or_insert_with(|| len as u16);
            *id
        };
        let mut instructions = Vec::with_capacity(raw.len());
        for (name, instruction) in raw {
            let id = get_or_set(&mut names, name);
            let instruction = match instruction {
                Instruction::Absolute { coord } => Instruction::Absolute { coord },
                Instruction::Relative { anchor, offset } => {
                    let anchor = get_or_set(&mut names, anchor);
                    Instruction::Relative { anchor, offset }
                }
                Instruction::Between { start, end } => {
                    let start = get_or_set(&mut names, start);
                    let end = get_or_set(&mut names, end);
                    Instruction::Between { start, end }
                }
            };
            instructions.push((id, instruction));
        }
        let system = instructions
            .into_iter()
            .map(|(id, instruction)| {
                let mut entries = Vec::with_capacity(3);
                let (x, y) = match instruction {
                    Instruction::Absolute { coord } => {
                        entries.push((usize::from(id), Frac::one()));
                        (Frac::from(coord.x), Frac::from(coord.y))
                    }
                    Instruction::Relative { anchor, offset } => {
                        entries.push((usize::from(id), Frac::one()));
                        entries.push((usize::from(anchor), -Frac::one()));
                        (Frac::from(offset.x), Frac::from(offset.y))
                    }
                    Instruction::Between { start, end } => {
                        // 2 * target - start - end = 0
                        entries.push((usize::from(id), Frac::from(2)));
                        entries.push((usize::from(start), -Frac::one()));
                        entries.push((usize::from(end), -Frac::one()));
                        (Frac::zero(), Frac::zero())
                    }
                };
                (SparseCoeff::new(entries), Vector2D::new(x, y))
            })
            .collect();
        let system = LinearSystem::gauss_jordan(names.len(), system);
        Ok(Self { system })
    }

    fn part1(&self) -> String {
        let coord = self.system.find_pivot(0);
        format!("{},{}", coord.x, coord.y)
    }

    fn part2(&self) -> String {
        let coord = self.system.find_pivot(1);
        format!("{},{}", coord.x, coord.y)
    }
}

// WARNING: DO NOT CHANGE THE LINE BELOW.
chore!(env!("CARGO_PKG_NAME"));
