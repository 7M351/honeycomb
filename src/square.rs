use ::std::ops::{Add, Sub};
use crate::{Direction, Edge};

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub struct Cartesian {
    x: i32,
    y: i32,
}

impl Cartesian {
    fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

impl Add for Cartesian {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        let Self { x, y } = self;
        let Self { x: x1, y: y1} = other;

        Self {
            x: x + x1,
            y: y + y1,
        }
    }
}

impl Sub for Cartesian {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        let Self { x, y } = self;
        let Self { x: x1, y: y1} = other;

        Self {
            x: x - x1,
            y: y - y1,
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub enum Orthogonal {
    East,
    West,
    North,
    South,
}

impl Orthogonal {
    fn reverse(self) -> Self {
        use Orthogonal::*;
        match self {
            East => West,
            West => East,
            North => South,
            South => North,
        }
    }

    fn offset(self) -> Cartesian {
        use Orthogonal::*;
        match self {
            East =>  Cartesian::new( 1,  0),
            West =>  Cartesian::new(-1,  0),
            North => Cartesian::new( 0,  1),
            South => Cartesian::new( 0, -1),
        }
    }
}

impl Direction for Orthogonal {
    type Coord = Cartesian;
    type Distance = u32;

    fn edge_from(&self, coord: Self::Coord) -> Edge<Self::Coord, Self::Distance, Self> {
        Edge {
            destination: coord + self.offset(),
            distance: 1,
            value: self.reverse(),
        }
    }

    fn list() -> &'static [Self] {
        use Orthogonal::*;
        &[East, North, West, South]
    }
}

#[derive(Copy, Clone, Debug)]
pub enum Diagonal {
    East,
    West,
    North,
    South,
    NorthEast,
    SouthWest,
    NorthWest,
    SouthEast,
}

impl Diagonal {
    fn reverse(self) -> Self {
        use Diagonal::*;
        match self {
            East => West,
            West => East,
            North => South,
            South => North,
            NorthEast => SouthWest,
            SouthWest => NorthEast,
            NorthWest => SouthEast,
            SouthEast => NorthWest,
        }
    }
    fn offset(self) -> Cartesian {
        use Diagonal::*;
        match self {
            East =>  Cartesian::new( 1,  0),
            West =>  Cartesian::new(-1,  0),
            North => Cartesian::new( 0,  1),
            South => Cartesian::new( 0, -1),
            NorthEast => Cartesian::new( 1,  1),
            SouthWest => Cartesian::new(-1, -1),
            NorthWest => Cartesian::new(-1,  1),
            SouthEast => Cartesian::new( 1, -1),
        }
    }
    fn distance(self) -> u32 {
        use Diagonal::*;
        match self {
            East  |
            West  |
            North |
            South => 12,           
            NorthEast |
            SouthWest |
            NorthWest |
            SouthEast => 17,
        }
    }
}

impl Direction for Diagonal {
    type Coord = Cartesian;
    type Distance = u32;

    fn edge_from(&self, coord: Self::Coord) -> Edge<Self::Coord, Self::Distance, Self> {
        Edge {
            destination: coord + self.offset(),
            distance: self.distance(),
            value: self.reverse(),
        }
    }
    fn list() -> &'static [Self] {
        use Diagonal::*;
        &[East, NorthEast, North, NorthWest, West, SouthWest, South, SouthEast]
    }
}
