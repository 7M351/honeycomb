use ::std::ops::{Add, Sub};
use crate::{Direction, Edge};

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Axial {
    q: i32,
    r: i32,
}

impl Add for Axial {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        let Self {mut q, mut r} = self;
        let Self {q: q1, r: r1} = other;
        q += q1;
        r += r1;

        Self {q, r}
    }
}

impl Sub for Axial {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        let Self {mut q, mut r} = self;
        let Self {q: q1, r: r1} = other;
        q -= q1;
        r -= r1;

        Self {q, r}
    }
}

impl Axial {
    pub const fn new(q: i32, r: i32) -> Self {
        Self {q, r}
    }
    pub const fn to_cubic(self) -> Cubic {
        let Self {q, r} = self;
        let s = -q -r;

        Cubic {q, r, s}
    }
    pub const fn to_rectangular(self) -> Rectangular {
        let Self {q, r} = self;
        
        Rectangular {
            x: q,
            y: -2*r - q,
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub struct Cubic {
    q: i32,
    r: i32,
    s: i32,
}

impl Cubic {
    pub const fn new(q: i32, r: i32, s: i32) -> Option<Self> {
        if q + r + s == 0 { Some(Self {q, r, s}) }
        else { None }
    }
    pub const fn len(self) -> u32 {
        let Self {q, r, s} = self;

        let dq = q.abs() as u32;
        let dr = r.abs() as u32;
        let ds = s.abs() as u32;

        (dq + dr + ds) / 2
    }
    pub const fn to_axial(self) -> Axial {
        let Self {q, r, ..} = self;

        Axial {q, r}
    }
    pub const fn to_tuple(self) -> (i32, i32, i32) {
        let Self {q, r, s} = self;

        (q, r, s)
    }
}

#[derive(Copy, Clone, Debug)]
pub struct Rectangular {
    x: i32,
    y: i32,
}

impl Rectangular {
    pub const fn new(x: i32, y: i32) -> Option<Self> {
        if (x + y).rem_euclid(2) == 0 { Some(Self {x, y}) }
        else { None }
    }
    pub const fn to_axial(self) -> Axial {
        let Self {x, y} = self;

        Axial {
            q: x,
            r: (-x - y)/2,
        }
    }
    pub const fn to_tuple(self) -> (i32, i32){
        let Self {x, y} = self;
        (x, y)
    }
}

#[derive(Copy, Clone, Debug)]
pub enum HexDir {
    QmR,
    RmS,
    SmQ,
    RmQ,
    SmR,
    QmS,
}

impl HexDir {
    pub fn offset(self) -> Axial {
        use HexDir::*;
        let cubic = match self {
            QmR => Cubic {q: 1, r: -1, s: 0},
            RmS => Cubic {r: 1, s: -1, q: 0},
            SmQ => Cubic {s: 1, q: -1, r: 0},
            RmQ => Cubic {r: 1, q: -1, s: 0},
            SmR => Cubic {s: 1, r: -1, q: 0},
            QmS => Cubic {q: 1, s: -1, r: 0},
        };
        
        cubic.to_axial()
    }
    pub fn reverse(self) -> Self {
        use HexDir::*;
        match self {
            QmR => RmQ,
            RmS => SmR,
            SmQ => QmS,
            RmQ => QmR,
            SmR => RmS,
            QmS => SmQ,
        }
    }
}

impl Direction for HexDir {   
    type Coord = Axial;
    type Distance = u32;
    
    fn edge_from(&self, coord: Self::Coord) -> Edge<Self::Coord, Self::Distance, Self> {
        Edge {
            destination: coord + self.offset(),
            distance: 1,
            value: self.reverse(),
        }
    }
    fn list() -> &'static [Self] {
        use HexDir::*;
        &[QmS, RmS, RmQ, SmQ, SmR, QmR]
    }
}

