use anyhow::Result;
use itertools::Itertools;
use ndarray::prelude::*;
use nom::{
    IResult, Parser,
    branch::alt,
    character::complete::{char, line_ending},
    combinator::{map, value},
    multi::{many1, separated_list1},
};
use util::{Solution, chore, parser, vector::Vector2D};

#[derive(Clone, Copy)]
enum Direction {
    Up = 0b0001,
    Right = 0b0010,
    Down = 0b0100,
    Left = 0b1000,
}

impl TryFrom<u8> for Direction {
    type Error = ();

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        use Direction::{Down, Left, Right, Up};

        match value {
            x if x == Up as u8 => Ok(Up),
            x if x == Right as u8 => Ok(Right),
            x if x == Down as u8 => Ok(Down),
            x if x == Left as u8 => Ok(Left),
            _ => panic!("Invalid direction value: {value:08b}"),
        }
    }
}

impl From<Direction> for Vector2D<isize> {
    fn from(value: Direction) -> Self {
        use Direction::{Down, Left, Right, Up};

        match value {
            Up => Self { x: -1, y: 0 },
            Right => Self { x: 0, y: 1 },
            Down => Self { x: 1, y: 0 },
            Left => Self { x: 0, y: -1 },
        }
    }
}

impl Direction {
    const ALL: [Self; 4] = [Self::Up, Self::Right, Self::Down, Self::Left];

    const fn opposite(self) -> Self {
        use Direction::{Down, Left, Right, Up};

        match self {
            Up => Down,
            Right => Left,
            Down => Up,
            Left => Right,
        }
    }

    fn unpack(value: u8) -> impl Iterator<Item = Self> {
        Self::ALL
            .into_iter()
            .filter(move |&dir| value & dir as u8 != 0)
    }
}

/// Compact representation of a cell state
///
/// - High 4 bits: walls
/// - Low 4 bits: connections
#[derive(Clone, Copy, Default, Eq, Hash, PartialEq)]
struct State(u8);

impl State {
    const OBSTRUCTION: Self = Self::from_connections(0);
    const VERTICAL: Self = Self::from_connections(Direction::Up as u8 | Direction::Down as u8);
    const HORIZONTAL: Self = Self::from_connections(Direction::Left as u8 | Direction::Right as u8);
    const UP_RIGHT: Self = Self::from_connections(Direction::Up as u8 | Direction::Right as u8);
    const DOWN_RIGHT: Self = Self::from_connections(Direction::Down as u8 | Direction::Right as u8);
    const DOWN_LEFT: Self = Self::from_connections(Direction::Down as u8 | Direction::Left as u8);
    const UP_LEFT: Self = Self::from_connections(Direction::Up as u8 | Direction::Left as u8);

    const fn from_connections(bits: u8) -> Self {
        Self(!bits << 4 | bits & 0b1111)
    }

    const fn weight(self) -> usize {
        match self {
            Self::VERTICAL => 2,
            Self::HORIZONTAL => 3,
            Self::DOWN_RIGHT => 5,
            Self::DOWN_LEFT => 7,
            Self::UP_RIGHT => 11,
            Self::UP_LEFT => 13,
            _ => 0,
        }
    }

    const fn block(mut self, dir: Direction) -> Self {
        self.0 |= (dir as u8) << 4;
        self
    }

    const fn connect(mut self, dir: Direction) -> Self {
        self.0 |= dir as u8;
        self
    }

    const fn blocked(self) -> u8 {
        self.0 >> 4
    }

    const fn connected(self) -> u8 {
        self.0 & 0b1111
    }

    const fn undetermined(self) -> u8 {
        !(self.blocked() | self.connected()) & 0b1111
    }

    const fn is_determined(self) -> bool {
        self.determine().is_some()
    }

    const fn determine(self) -> Option<Self> {
        match (self.blocked().count_ones(), self.connected().count_ones()) {
            (3.., _) => Some(Self::OBSTRUCTION),
            (2, _) => Some(Self::from_connections(!self.blocked())),
            (_, 2) => Some(Self::from_connections(self.connected())),
            _ => None,
        }
    }
}

#[derive(Clone)]
struct DisjointSet {
    segment: Vec<usize>,
    width: usize,
}

impl DisjointSet {
    fn new(width: usize, height: usize) -> Self {
        let mut segment = vec![0; width * height];
        for (id, seg) in segment.iter_mut().enumerate() {
            *seg = id;
        }
        Self { segment, width }
    }

    const fn key(&self, coord: Vector2D<usize>) -> usize {
        coord.x * self.width + coord.y
    }

    fn find(&mut self, coord: Vector2D<usize>) -> usize {
        let mut root = self.segment[self.key(coord)];
        while self.segment[root] != root {
            root = self.segment[root];
        }
        let mut curr = self.key(coord);
        while self.segment[curr] != root {
            let next = self.segment[curr];
            self.segment[curr] = root;
            curr = next;
        }

        root
    }

    fn join(&mut self, this: Vector2D<usize>, other: Vector2D<usize>) {
        let this_root = self.find(this);
        let other_root = self.find(other);
        if this_root == other_root {
            return;
        }

        self.segment[this_root] = other_root;
    }
}

#[derive(Clone)]
struct BoardState {
    grid: Array2<State>,
    segments: DisjointSet,
}

impl BoardState {
    fn neighbor(&self, coord: Vector2D<usize>, dir: Direction) -> Option<Vector2D<usize>> {
        let n = coord.op(dir.into(), |(v, dv)| v.wrapping_add_signed(dv));
        (n.x < self.grid.nrows() && n.y < self.grid.ncols()).then_some(n)
    }

    /// The only way to extend the path at `coord` without closing a loop.
    fn forced_connection(&mut self, coord: Vector2D<usize>) -> Option<Direction> {
        let state = self.grid[coord.as_arr()];
        if state.is_determined() || state.connected().count_ones() != 1 {
            return None;
        }
        let id = self.segments.find(coord);
        Direction::unpack(state.undetermined())
            .filter(|&dir| {
                self.neighbor(coord, dir)
                    .is_some_and(|n| self.segments.find(n) != id)
            })
            .exactly_one()
            .ok()
    }

    fn connect(&mut self, coord: Vector2D<usize>, dir: Direction) {
        let cell = &mut self.grid[coord.as_arr()];
        *cell = cell.connect(dir);
        self.deduce(vec![coord]);
    }

    fn cost(&self) -> usize {
        self.grid
            .indexed_iter()
            .map(|((r, c), state)| state.weight() * (1 + r + 1000 * c))
            .sum()
    }

    fn deduce(&mut self, mut frontier: Vec<Vector2D<usize>>) {
        while let Some(coord) = frontier.pop() {
            // Determine this cell
            let Some(state) = self.grid[coord.as_arr()].determine() else {
                unreachable!(
                    "Every coordinate in frontier should be unique, but got {:08b} at {:?}",
                    self.grid[coord.as_arr()].0,
                    coord
                );
            };
            self.grid[coord.as_arr()] = state;

            // Update neighbors
            for dir in Direction::ALL {
                let Some(neighbor) = self.neighbor(coord, dir) else {
                    continue;
                };
                let cell = self.grid[neighbor.as_arr()];
                self.grid[neighbor.as_arr()] = if state.connected() & dir as u8 != 0 {
                    self.segments.join(coord, neighbor);
                    cell.connect(dir.opposite())
                } else {
                    cell.block(dir.opposite())
                };
                if !cell.is_determined() && self.grid[neighbor.as_arr()].is_determined() {
                    frontier.push(neighbor);
                }
            }
        }
    }
}

struct Puzzle {
    board: BoardState,
}

impl Puzzle {
    fn parse_cell(input: &str) -> IResult<&str, State> {
        alt((
            value(State::default(), char('.')),
            value(State::OBSTRUCTION, char('#')),
            value(State::VERTICAL, char('|')),
            value(State::HORIZONTAL, char('-')),
            value(State::DOWN_RIGHT, char('F')),
            value(State::DOWN_LEFT, char('7')),
            value(State::UP_RIGHT, char('L')),
            value(State::UP_LEFT, char('J')),
        ))
        .parse_complete(input)
    }

    fn parse_grid(input: &str) -> IResult<&str, Array2<State>> {
        map(
            separated_list1(line_ending, many1(Self::parse_cell)),
            |grid| {
                let rows = grid.len();
                let cols = grid[0].len();
                Array2::from_shape_fn((rows, cols), |(r, c)| grid[r][c])
            },
        )
        .parse_complete(input)
    }
}

impl Solution for Puzzle {
    fn parse<const E: bool>(input: &str) -> Result<Self> {
        let mut grid = parser::parse_input_str(input, Self::parse_grid)?;
        // Block all edges
        for (side, dir) in [
            (s![0, ..], Direction::Up),
            (s![.., 0], Direction::Left),
            (s![-1, ..], Direction::Down),
            (s![.., -1], Direction::Right),
        ] {
            grid.slice_mut(side).mapv_inplace(|s| s.block(dir));
        }
        let frontier = (0..grid.nrows())
            .cartesian_product(0..grid.ncols())
            .filter_map(|(r, c)| grid[(r, c)].is_determined().then_some(Vector2D::new(r, c)))
            .collect::<Vec<_>>();
        let segments = DisjointSet::new(grid.ncols(), grid.nrows());
        let mut board = BoardState { grid, segments };
        board.deduce(frontier);
        Ok(Self { board })
    }

    fn part1(&self) -> String {
        self.board.cost().to_string()
    }

    fn part2(&self) -> String {
        let mut board = self.board.clone();
        // All free cells to be determined
        let mut pending = board
            .grid
            .indexed_iter()
            .filter(|(_, state)| !state.is_determined())
            .map(|((r, c), _)| Vector2D::new(r, c))
            .collect::<Vec<_>>();

        while !pending.is_empty() {
            let before = pending.len();
            pending.retain(|&coord| match board.forced_connection(coord) {
                Some(dir) => {
                    board.connect(coord, dir);
                    false
                }
                None => !board.grid[coord.as_arr()].is_determined(),
            });
            assert!(pending.len() < before, "no forced moves left");
        }

        board.cost().to_string()
    }
}

// WARNING: DO NOT CHANGE THE LINE BELOW.
chore!(env!("CARGO_PKG_NAME"));
