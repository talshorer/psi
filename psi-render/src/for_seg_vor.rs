//! force-segment-voronoi
//!
//! This module takes each land in a layout, and treats it as a point. The outer ring are used as
//! anchors based on their boundaries, forming the exterior of a square, with the corner lands at
//! the corners of the square.
//! Then, we apply `force_graph` to them, to let non-anchored points reach their position.
//! Once all points are fixed, we treat the boundary segments, and the edges between points, as
//! input segments for voronoi.
//! Since each input segment/point in voronoi produces a cell, we then get multiple cells per
//! land. Those are deduplicated by eliminating duplicate edges, and stitching together all the
//! surviving edges of each land into a polygon.

use std::collections::{BTreeMap, BTreeSet, HashMap, hash_map::Entry};

use euclid::{Point2D, Scale};
use psi_svg::{
    PolyLands, Segment, UnitSquarePoint,
    edge::linear_boundary_position,
    poly::{Poly, PolyBuilder},
    units::{RawUnitSquarePoint, UnitSquare},
};
use psi_topology::layout::{Boundary, Corner, Edge, LandNum, Layout, Terrain};

struct Voronoi;
const VORONOI_RESOLUTION_RAW: i64 = 1000;
const VORONOI_RESOLUTION: Scale<f64, UnitSquare, Voronoi> =
    Scale::new(VORONOI_RESOLUTION_RAW as f64);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Anchor {
    point: UnitSquarePoint,
    segment: Segment,
    bvg: (
        boostvoronoi::geometry::Point<i64>,
        boostvoronoi::geometry::Point<i64>,
    ),
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct LandData {
    land: LandNum,
    terrain: Terrain,
    anchor: Option<Anchor>,
}

struct Graph<'a> {
    layout: &'a Layout,
    inner: force_graph::ForceGraph<LandData, ()>,
}

impl<'a> Graph<'a> {
    fn evolve(&mut self, steps: usize) {
        for _ in 0..steps {
            self.inner.update(1.0 / 60.0);
        }
    }

    fn build(layout: &'a Layout) -> Self {
        GraphBuilder::new(layout)
            .corner(Corner::Clock1)
            .corner(Corner::Clock5)
            .corner(Corner::Clock7)
            .corner(Corner::Clock11)
            .edge(Edge::Clock3)
            .edge(Edge::Clock6)
            .edge(Edge::Clock9)
            .finalize(RawUnitSquarePoint::new(
                -linear_boundary_position(Boundary(1)),
                0.5,
            ))
    }

    fn bvg_point(v: RawUnitSquarePoint) -> boostvoronoi::geometry::Point<i64> {
        let v = v * VORONOI_RESOLUTION;
        boostvoronoi::geometry::Point::new(v.x as i64, v.y as i64)
    }

    fn to_voronoi(
        &self,
    ) -> Result<(boostvoronoi::diagram::Diagram, VoronoiLands), boostvoronoi::BvError> {
        let mut lands = VoronoiLands::default();
        let diagram = boostvoronoi::builder::Builder::default()
            .with_segments({
                let mut nodes = BTreeMap::new();
                self.inner.visit_nodes(|node| {
                    if matches!(node.data.user_data.terrain, Terrain::Ocean) {
                        return;
                    }
                    let point = RawUnitSquarePoint::new(node.x().into(), node.y().into());
                    assert!(UnitSquarePoint::Raw(point).within_unit_square());
                    nodes.insert(node.data.user_data.land, (node.data.user_data, point));
                });
                let mut lines = Vec::new();
                for (data, point) in nodes.values() {
                    let bvg_point = Self::bvg_point(*point);
                    if let Some(anchor) = data.anchor {
                        let a0 = anchor.bvg.0;
                        if bvg_point != a0 {
                            lines.push(boostvoronoi::geometry::Line::new(bvg_point, a0));
                            lands.push(*data);
                        }
                        let a1 = anchor.bvg.1;
                        if bvg_point != a1 {
                            lines.push(boostvoronoi::geometry::Line::new(bvg_point, a1));
                            lands.push(*data);
                        }
                    }
                    for (data2, adj) in self
                        .layout
                        .internal_adjacencies
                        .get(&data.land)
                        .iter()
                        .flat_map(|m| m.iter())
                        .flat_map(|adj| nodes.get(adj))
                    {
                        // TODO can be more clever here with edge comparison, but need to account for corners and coastals
                        if let Some(anchor1) = data.anchor
                            && let Some(anchor2) = data2.anchor
                            && (anchor1.bvg.0.x == anchor2.bvg.0.x
                                || anchor1.bvg.0.x == anchor2.bvg.1.x
                                || anchor1.bvg.1.x == anchor2.bvg.0.x
                                || anchor1.bvg.1.x == anchor2.bvg.1.x
                                || anchor1.bvg.0.y == anchor2.bvg.0.y
                                || anchor1.bvg.0.y == anchor2.bvg.1.y
                                || anchor1.bvg.1.y == anchor2.bvg.0.y
                                || anchor1.bvg.1.y == anchor2.bvg.1.y)
                        {
                            continue;
                        }
                        let mid = *point + (*adj - *point) * 0.5;
                        lines.push(boostvoronoi::geometry::Line::new(
                            bvg_point,
                            Self::bvg_point(mid),
                        ));
                        lands.push(*data);
                    }
                }

                const LO: i64 = -VORONOI_RESOLUTION_RAW;
                const HI: i64 = VORONOI_RESOLUTION_RAW + 1;
                const INFINITY_POINTS: [Point2D<i64, Voronoi>; 4] = [
                    Point2D::new(LO, LO),
                    Point2D::new(LO, HI),
                    Point2D::new(HI, HI),
                    Point2D::new(HI, LO),
                ];
                for (c1, c2) in INFINITY_POINTS
                    .iter()
                    .zip(INFINITY_POINTS.iter().cycle().skip(1))
                {
                    lines.push(boostvoronoi::geometry::Line::new(
                        boostvoronoi::geometry::Point::new(c1.x, c1.y),
                        boostvoronoi::geometry::Point::new(c2.x, c2.y),
                    ));
                }

                lines
            })?
            .build()?;
        Ok((diagram, lands))
    }
}

struct GraphBuilder<'a> {
    layout: &'a Layout,
    open: BTreeSet<LandNum>,
    graph: force_graph::ForceGraph<LandData, ()>,
    indices: HashMap<LandNum, force_graph::DefaultNodeIdx>,
}

impl<'a> GraphBuilder<'a> {
    fn new(layout: &'a Layout) -> Self {
        let open = layout.terrains.keys().copied().collect();
        Self {
            layout,
            open,
            graph: force_graph::ForceGraph::new(Default::default()),
            indices: HashMap::new(),
        }
    }

    fn land(&mut self, land: LandNum, anchor: Option<(UnitSquarePoint, Segment)>) {
        assert!(self.open.remove(&land));
        let (point, segment) = anchor.unzip();
        let resolved = point.map(UnitSquarePoint::resolve);
        self.indices.insert(
            land,
            self.graph.add_node(force_graph::NodeData {
                x: resolved.map(|p| p.x as f32).unwrap_or(0.0),
                y: resolved.map(|p| p.y as f32).unwrap_or(0.0),
                mass: 0.0,
                is_anchor: resolved.is_some(),
                user_data: LandData {
                    land,
                    terrain: self.layout.terrains[&land],
                    anchor: segment.map(|segment| Anchor {
                        point: point.expect("segment already verified to be Some"),
                        segment,
                        bvg: (
                            Graph::bvg_point(segment.0.resolve()),
                            Graph::bvg_point(segment.1.resolve()),
                        ),
                    }),
                },
            }),
        );
    }

    fn corner(&mut self, corner: Corner) -> &mut Self {
        let point = UnitSquarePoint::Corner(corner);
        let anchor = Segment(
            psi_topology::layout::COUNTER_CLOCKWISE
                .corner_to_edge(corner)
                .map_or(point, |edge| {
                    let boundary = self.layout.edges[edge].boundaries.last().copied().unwrap();
                    UnitSquarePoint::Edge(edge, boundary)
                }),
            psi_topology::layout::CLOCKWISE
                .corner_to_edge(corner)
                .map_or(point, |edge| {
                    let boundary = self.layout.edges[edge].boundaries.first().copied().unwrap();
                    UnitSquarePoint::Edge(edge, boundary)
                }),
        );
        self.land(self.layout.corner(corner), Some((point, anchor)));
        self
    }

    fn edge(&mut self, edge: Edge) -> &mut Self {
        let ledge = &self.layout.edges[edge];
        for (idx, land) in ledge.lands[1..ledge.lands.len() - 1]
            .iter()
            .copied()
            .enumerate()
        {
            let anchor = Segment(
                UnitSquarePoint::Edge(edge, ledge.boundaries[idx]),
                UnitSquarePoint::Edge(edge, ledge.boundaries[idx + 1]),
            );
            let a0 = anchor.0.resolve();
            let a1 = anchor.1.resolve();
            let point = a0 + (a1 - a0) * 0.5;
            self.land(land, Some((UnitSquarePoint::Raw(point), anchor)));
        }
        self
    }

    fn finalize(&mut self, ocean: RawUnitSquarePoint) -> Graph<'a> {
        let point = UnitSquarePoint::Raw(ocean);
        self.land(LandNum(0), Some((point, Segment(point, point))));

        for land in self.open.clone() {
            self.land(land, None);
        }

        for (land1, adj) in &self.layout.internal_adjacencies {
            for land2 in adj {
                if land1 >= land2 {
                    continue;
                }
                self.graph
                    .add_edge(self.indices[land1], self.indices[land2], Default::default());
            }
        }

        Graph {
            layout: self.layout,
            inner: std::mem::replace(
                &mut self.graph,
                force_graph::ForceGraph::new(Default::default()),
            ),
        }
    }
}

#[derive(Default)]
struct VoronoiLands {
    by_src_idx: Vec<LandNum>,
    data: HashMap<LandNum, LandData>,
}

impl VoronoiLands {
    fn push(&mut self, data: LandData) {
        self.by_src_idx.push(data.land);
        match self.data.entry(data.land) {
            Entry::Occupied(occupied_entry) => assert_eq!(*occupied_entry.get(), data),
            Entry::Vacant(vacant_entry) => {
                vacant_entry.insert(data);
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct SegmentKey(u32, u32);

impl SegmentKey {
    const fn reverse(&self) -> Self {
        Self(self.1, self.0)
    }
}

struct VoronoiPost<'a> {
    diagram: &'a boostvoronoi::diagram::Diagram,
    lands: &'a VoronoiLands,
    cells: BTreeMap<LandNum, BTreeMap<SegmentKey, Segment>>,
}

impl<'a> VoronoiPost<'a> {
    fn new(diagram: &'a boostvoronoi::diagram::Diagram, lands: &'a VoronoiLands) -> Self {
        Self {
            diagram,
            lands,
            cells: Default::default(),
        }
    }

    fn unbvg_point(
        v: &boostvoronoi::diagram::Vertex,
        anchor: Option<&Anchor>,
    ) -> Option<UnitSquarePoint> {
        let raw = Point2D::new(v.x(), v.y()) / VORONOI_RESOLUTION;
        match anchor {
            Some(anchor) => {
                let arr = [v.x(), v.y()];
                <[_; _]>::from(anchor.bvg)
                    .into_iter()
                    .zip([anchor.segment.0, anchor.segment.1])
                    .find_map(|(v, p)| (v.as_f64() == arr).then_some(p))
                    .or_else(|| {
                        let resolved = anchor.point.resolve();
                        if matches!(anchor.point, UnitSquarePoint::Corner(_))
                            && (resolved - raw).length() < VORONOI_RESOLUTION.inverse().get()
                        {
                            Some(anchor.point)
                        } else {
                            (raw != resolved).then_some(UnitSquarePoint::Raw(raw))
                        }
                    })
            }
            None => Some(UnitSquarePoint::Raw(raw)),
        }
    }

    fn edge_to_segment(
        diagram: &boostvoronoi::diagram::Diagram,
        edge_id: boostvoronoi::diagram::EdgeIndex,
        anchor: Option<&Anchor>,
    ) -> Option<(SegmentKey, Segment)> {
        let v0 = diagram.edge_get_vertex0(edge_id).ok().flatten()?;
        let p0 = diagram.vertex(v0).ok()?;
        let v1 = diagram.edge_get_vertex1(edge_id).ok().flatten()?;
        let p1 = diagram.vertex(v1).ok()?;

        Some((
            SegmentKey(v0.u32(), v1.u32()),
            Segment(
                Self::unbvg_point(p0, anchor)?,
                Self::unbvg_point(p1, anchor)?,
            ),
        ))
    }

    fn cell(&mut self, cell: &boostvoronoi::diagram::Cell) {
        let Some(land) = self
            .lands
            .by_src_idx
            .get(cell.source_index().usize())
            .and_then(|land| self.lands.data.get(land))
        else {
            return;
        };

        let edges = self.cells.entry(land.land).or_default();
        for edge_id in self.diagram.cell_edge_iterator(cell.id()) {
            let Some((key, segment)) =
                Self::edge_to_segment(self.diagram, edge_id, land.anchor.as_ref())
            else {
                continue;
            };
            if edges.remove(&key.reverse()).is_none() {
                edges.insert(key, segment);
            }
        }
    }

    fn polys(mut self) -> BTreeMap<LandNum, (Terrain, Poly)> {
        for cell in self.diagram.cells().iter() {
            self.cell(cell)
        }

        self.cells
            .iter()
            .map(|(land, edges)| {
                let (first_key, first_segment) = edges.iter().next().unwrap();
                let mut edge_by_vidx = edges
                    .iter()
                    .map(|(k, v)| (k.0, (k.1, *v)))
                    .collect::<BTreeMap<_, _>>();
                assert_eq!(edge_by_vidx.len(), edges.len());
                edge_by_vidx.remove(&first_key.0);

                let mut poly = PolyBuilder::default();
                let mut segment = *first_segment;
                poly.push(segment.0);
                let mut next = first_key.1;
                while !edge_by_vidx.is_empty() {
                    (next, segment) = edge_by_vidx.remove(&next).unwrap();
                    poly.push(segment.0);
                }
                assert_eq!(next, first_key.0);
                let poly = poly.poly();
                let terrain = self.lands.data[land].terrain;
                (*land, (terrain, poly))
            })
            .collect()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ForSegVorError {
    #[error("Voronoi({0})")]
    Voronoi(#[from] boostvoronoi::BvError),
}

pub(crate) fn for_seg_vor(layout: &Layout) -> Result<PolyLands, ForSegVorError> {
    let mut graph = Graph::build(layout);
    graph.evolve(1000);
    let (diagram, lands) = graph.to_voronoi()?;
    Ok(PolyLands(VoronoiPost::new(&diagram, &lands).polys()))
}
