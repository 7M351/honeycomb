This library provides graph representations of the three regular planar honeycombs (triangle, square, hexagon).

# Overview

`trait Graph` represents a generic graph which can be queried for all `Edge`s from a given node.
This `struct Edge` reports at which node it ends (node where the edge begins is known from context), and its length.
The edge may currently contain an additional `value` (whose type is selected by implementor).
The provided graph implementation of regular tilings of the plane (triangle, square, hexagon) fill this value
with backward direction of the edge (an `enum`).

There are multiple direction `enum`s for a given tiling (for instance with and without diagonal edges
for the square grid).
This is not accomodated by the `Graph` trait but rather by its (sole provided) implementor
`struct GridBlockerMap<...>`, which is limited to structured grids by virtue of the list of directions
from a node being pre-defined and finite.
It implemens tilings whose individual tiles may be tagged as impassable.
It is generic over (1) coordinate representation of tiles, and (2) a direction `enum` type.
The direction type provides transitions between tiles' coordinates, as well as distance measurements.
The coordinate type is not itself particularly trait-constrained.
