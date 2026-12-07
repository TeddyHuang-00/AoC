use anyhow::Result;
use nom::{
    IResult, Parser, branch::alt, character::complete::char, combinator::value, multi::many1,
};
use util::{Solution, chore, parser};

struct Puzzle {
    instructions: Vec<u8>,
}

impl Puzzle {
    fn parse_instruction(input: &str) -> IResult<&str, u8> {
        alt((
            value(0, char('r')),
            value(1, char('o')),
            value(2, char('y')),
            value(3, char('g')),
            value(4, char('b')),
            value(5, char('v')),
        ))
        .parse_complete(input)
    }

    const fn step_length(last: u8, next: u8) -> u8 {
        (next + 5 - last) % 6 + 1
    }
}

impl Solution for Puzzle {
    fn parse<const E: bool>(input: &str) -> Result<Self> {
        let instructions = parser::parse_input_str(input, many1(Self::parse_instruction))?;
        Ok(Self { instructions })
    }

    fn part1(&self) -> String {
        (u16::from(Self::step_length(0, self.instructions[0]))
            + self
                .instructions
                .array_windows()
                .map(|&[last, next]| u16::from(Self::step_length(last, next)))
                .sum::<u16>())
        .to_string()
    }

    fn part2(&self) -> String {
        let counts =
            self.instructions
                .iter()
                .copied()
                .fold([0u16; 6], |mut counts, instruction| {
                    counts[instruction as usize] += 1;
                    counts
                });
        let mut pos = 0;
        let mut total_steps = 0;
        let mut instruction = 0;
        loop {
            let cnt = counts[instruction as usize];
            if cnt != 0 {
                total_steps += u16::from(Self::step_length(pos, instruction)) + (cnt - 1) * 6;
                pos = instruction;
            }
            instruction = (instruction + 5) % 6;
            if instruction == 0 && total_steps != 0 {
                break;
            }
        }
        total_steps.to_string()
    }
}

// WARNING: DO NOT CHANGE THE LINE BELOW.
chore!(env!("CARGO_PKG_NAME"));
