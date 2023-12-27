use crate::{Direction, Edge};

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
struct Folded {
    u: i32,
    v: i32,
    h: bool,
}

#[derive(Copy, Clone, Debug)]
enum TriDir {
    A,
    B,
    C,
}

impl TriDir {
    fn reverse(self) -> Self {
        use TriDir::*;
        match self {
            A => A,
            B => C,
            C => B,
        }
    }
}

impl Direction for TriDir {
    type Coord = Folded;
    type Distance = u32;
    
    fn edge_from(&self, coord: Self::Coord) -> Edge<Self::Coord, Self::Distance, Self> {
        let Folded { u, v, h } = coord;

        use TriDir::*;
        let (u, v, h) = match self {
            A => if u == v {
                (u, v, !h)
            } else {
                (v, u, h)
            },
            B => (v + 1, u, h),
            C => (v, u - 1, h),
        };

        Edge {
            destination: Folded { u, v, h },
            distance: 1,
            value: self.reverse(),
        }
    }
    fn list() -> &'static [Self] {
        use TriDir::*;
        &[A, B, C]
    }
}
