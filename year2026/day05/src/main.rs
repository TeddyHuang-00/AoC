use std::{cmp::Reverse, collections::BinaryHeap};

use anyhow::Result;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{char, space1, u8},
    combinator::{map, value},
    multi::separated_list1,
    sequence::{delimited, preceded, separated_pair},
};
use util::{Solution, chore, hasher::FxHashSet, integer_as_key, parser};

#[derive(Clone, Copy)]
enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Octal,
    Backspace,
}

#[derive(Clone, Copy)]
struct SearchState {
    value: u64,
    step: u8,
}

integer_as_key!(SearchState, step);

impl SearchState {
    fn apply(&self, button: Button) -> Self {
        let mut value = self.value;
        match button {
            Button::Append(digit) => {
                value = value * 10 + u64::from(digit);
            }
            Button::Multiply(factor) => {
                value *= u64::from(factor);
            }
            Button::Divide(divisor) => {
                value /= u64::from(divisor);
            }
            Button::Replace(from, to) => {
                let from = u64::from(from);
                let to = u64::from(to);
                if value == 0 && from == 0 {
                    // The display is the string "0"; replacing 0 with `to`
                    // yields `to`.
                    value = to;
                } else {
                    let mut new_value = 0;
                    let mut multiplier = 1;
                    while value > 0 {
                        let digit = value % 10;
                        if digit == from {
                            new_value += to * multiplier;
                        } else {
                            new_value += digit * multiplier;
                        }
                        multiplier *= 10;
                        value /= 10;
                    }
                    value = new_value;
                }
            }
            Button::Octal => {
                let mut new_value = 0;
                let mut multiplier = 1;
                while value > 0 {
                    let digit = value % 8;
                    new_value += digit * multiplier;
                    multiplier *= 10;
                    value /= 8;
                }
                value = new_value;
            }
            Button::Backspace => {
                value /= 10;
            }
        }
        Self {
            value,
            step: self.step + 1,
        }
    }
}

struct Puzzle {
    buttons: Vec<Button>,
}

impl Puzzle {
    fn parse_button(input: &str) -> IResult<&str, Button> {
        delimited(
            char('['),
            alt((
                map(separated_pair(u8, tag("->"), u8), |(from, to)| {
                    Button::Replace(from, to)
                }),
                map(u8, Button::Append),
                map(preceded(char('*'), u8), Button::Multiply),
                map(preceded(char('/'), u8), Button::Divide),
                value(Button::Octal, tag("oct")),
                value(Button::Backspace, tag("bksp")),
            )),
            char(']'),
        )
        .parse(input)
    }
}

impl Solution for Puzzle {
    fn parse<const E: bool>(input: &str) -> Result<Self> {
        let buttons = parser::parse_input_str(input, separated_list1(space1, Self::parse_button))?;
        Ok(Self { buttons })
    }

    fn part1(&self) -> String {
        let mut seen = FxHashSet::from_iter([0]);
        let mut frontier = BinaryHeap::from_iter([Reverse(SearchState { value: 0, step: 0 })]);
        while let Some(Reverse(state)) = frontier.pop() {
            if state.step == 3 {
                break;
            }
            for &button in &self.buttons {
                let next_state = state.apply(button);
                if seen.insert(next_state.value) {
                    frontier.push(Reverse(next_state));
                }
            }
        }

        seen.into_iter().sum::<u64>().to_string()
    }

    fn part2(&self) -> String {
        let mut seen = FxHashSet::from_iter([0]);
        let mut frontier = BinaryHeap::from_iter([Reverse(SearchState { value: 0, step: 0 })]);
        while let Some(Reverse(state)) = frontier.pop() {
            for &button in &self.buttons {
                let next_state = state.apply(button);
                // More than 4 digits is not allowed.
                if next_state.value > 9999 {
                    continue;
                }
                if seen.insert(next_state.value) {
                    frontier.push(Reverse(next_state));
                }
            }
        }

        seen.into_iter().sum::<u64>().to_string()
    }
}

// WARNING: DO NOT CHANGE THE LINE BELOW.
chore!(env!("CARGO_PKG_NAME"));
