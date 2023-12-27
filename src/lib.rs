#![feature(impl_trait_in_assoc_type)]

pub mod square;
pub mod hexagon;
pub mod triangle;

use ::std::collections::HashSet;
use ::std::marker::PhantomData;

#[derive(Copy, Clone, Debug)]
pub struct Edge<Node, Distance, Value> {
    pub destination: Node,
    pub distance: Distance,
    // strangely named, contains backward direction in all provided implementations
    // TODO: investigate this further
    pub value: Value,
}

pub trait Graph {
    type NodeId;
    type Distance;
    type EdgeValue;
    type EdgeList: Iterator<Item = Edge<Self::NodeId, Self::Distance, Self::EdgeValue>>;
    
    fn edges(&self, node: Self::NodeId) -> Self::EdgeList;
}

pub trait Direction: Sized {
    type Coord;
    type Distance;

    fn edge_from(&self, coord: Self::Coord) -> Edge<Self::Coord, Self::Distance, Self>;
    fn list() -> &'static [Self];
}

pub struct GridBlockerMap<'m, Coord, Dir> {
    blockers: &'m HashSet<Coord>,
    _phantom: PhantomData<Dir>,
}

impl<'m, Coord, Dir> GridBlockerMap<'m, Coord, Dir> {
    pub fn new(blockers: &'m HashSet<Coord>) -> Self {
        Self {
            blockers,
            _phantom: PhantomData,
        }
    }

    pub fn blockers(&self) -> &'m HashSet<Coord> {
        self.blockers
    }
}

impl<'m, Coord, Dir> Graph for GridBlockerMap<'m, Coord, Dir>
where
    Dir: Direction<Coord = Coord> + 'static,
    Coord: Clone + Eq + ::std::hash::Hash + 'm,
{
    type NodeId = Coord;
    type Distance = Dir::Distance;
    type EdgeValue = Dir;
    // for some reason, this is "unstable" but the type cannot be stated explicitly
    // due to type parameters being closures (could try `impl Fn...` and hit the same wall)
    type EdgeList = impl Iterator<Item = Edge<Self::NodeId, Self::Distance, Self::EdgeValue>> + 'm;

    fn edges(&self, node: Self::NodeId) -> Self::EdgeList {
        Dir::list()
            .iter()
            .map( move |dir| dir.edge_from(node.clone()) )
            .filter( |edge| !self.blockers.contains(&edge.destination) )
    }
}

