use std::{collections::BTreeMap, fmt::Write, sync::LazyLock};

use either::Either;
use enum_map::{EnumMap, enum_map};
use euclid::{Angle, Point2D, Scale, Transform2D, Vector2D};
use psi_topology::layout::{
    Boundary, CLOCKWISE, COUNTER_CLOCKWISE, Corner, Edge, LandNum, Layout, SetupSymbol,
};

use crate::{
    edge::{EdgeCurve, EdgeCurveResolveSegment},
    poly::Poly,
    sample::{CubicCurve, CubicCurveSamples},
    units::{
        Directive, DirectivePoint, Pixel, RawDirectiveTransform, RawUnitSquarePoint, UnitSquare,
    },
};

pub mod assets;
pub mod edge;
pub mod poly;
pub mod sample;
pub mod units;

type PixelScale = Scale<f64, Directive, Pixel>;

#[derive(Debug)]
struct EdgeBoundaryPoint {
    edge: Edge,
    boundary: usize, // not `Boundary`. Can be `< Boundary::MIN` or > `Boundary::MAX`.
}

impl EdgeBoundaryPoint {
    const fn from_edge_boundary(edge: Edge, boundary: Boundary) -> Self {
        Self {
            edge,
            boundary: boundary.0,
        }
    }

    const fn from_corner_counter_clockwise(edge: Edge) -> Self {
        Self {
            edge,
            boundary: Boundary::MAX.0 + 1,
        }
    }

    const fn from_corner_clockwise(edge: Edge) -> Self {
        Self {
            edge,
            boundary: Boundary::MIN.0 - 1,
        }
    }

    fn from_corner(corner: Corner, bias: Edge) -> Option<Self> {
        if COUNTER_CLOCKWISE.corner_to_edge(corner) == Some(bias) {
            Some(Self::from_corner_counter_clockwise(bias))
        } else if CLOCKWISE.corner_to_edge(corner) == Some(bias) {
            Some(Self::from_corner_clockwise(bias))
        } else {
            None
        }
    }
}

struct DirectiveTransform<'a> {
    tilt: RawDirectiveTransform,
    edge_curve: &'a EdgeCurve<'a>,
    to_edge: EnumMap<Edge, RawDirectiveTransform>,
}

impl<'a> DirectiveTransform<'a> {
    fn new(theta: f64, edge_curve: &'a EdgeCurve<'a>) -> Self {
        let (sin, cos) = theta.sin_cos();
        let tilt = Transform2D::new(1.0, 0.0, cos, sin, 0.0, 0.0);
        let edge_transform = |edge, angle| {
            Transform2D::rotation(angle).then_translate(
                tilt.transform_point(UNIT_SQUARE_CORNERS[COUNTER_CLOCKWISE.edge_to_corner(edge)])
                    .to_vector(),
            )
        };
        Self {
            tilt,
            edge_curve,
            to_edge: enum_map! {
                Edge::Clock3 => edge_transform(Edge::Clock3, Angle::zero()),
                Edge::Clock6 => edge_transform(Edge::Clock6, Angle::radians(theta - std::f64::consts::PI)),
                Edge::Clock9 => edge_transform(Edge::Clock9, Angle::pi()),
            },
        }
    }

    fn resolve_point(&self, point: UnitSquarePoint) -> Point2D<f64, Directive> {
        match point {
            UnitSquarePoint::Raw(raw) => self.tilt.transform_point(raw),
            UnitSquarePoint::Edge(edge, boundary) => {
                self.to_edge[edge].transform_point(self.edge_curve.boundary(boundary))
            }
            UnitSquarePoint::Corner(corner) => {
                self.tilt.transform_point(UNIT_SQUARE_CORNERS[corner])
            }
        }
    }

    fn resolve_segment(
        &self,
        Segment(p0, p1): Segment,
    ) -> impl Iterator<Item = PathDirective<Directive>> {
        let edge_points = match (p0, p1) {
            (UnitSquarePoint::Raw(_), _) => None,
            (_, UnitSquarePoint::Raw(_)) => None,
            (UnitSquarePoint::Edge(e0, b0), UnitSquarePoint::Edge(e1, b1)) => Some((
                EdgeBoundaryPoint::from_edge_boundary(e0, b0),
                EdgeBoundaryPoint::from_edge_boundary(e1, b1),
            )),
            (UnitSquarePoint::Edge(e0, b0), UnitSquarePoint::Corner(c1)) => {
                EdgeBoundaryPoint::from_corner(c1, e0)
                    .map(|ebp1| (EdgeBoundaryPoint::from_edge_boundary(e0, b0), ebp1))
            }
            (UnitSquarePoint::Corner(c0), UnitSquarePoint::Edge(e1, b1)) => {
                EdgeBoundaryPoint::from_corner(c0, e1)
                    .map(|ebp0| (ebp0, EdgeBoundaryPoint::from_edge_boundary(e1, b1)))
            }
            (UnitSquarePoint::Corner(c0), UnitSquarePoint::Corner(c1)) => {
                if let Some(edge) = COUNTER_CLOCKWISE.corner_to_edge(c0)
                    && Some(edge) == CLOCKWISE.corner_to_edge(c1)
                {
                    Some((
                        EdgeBoundaryPoint::from_corner_counter_clockwise(edge),
                        EdgeBoundaryPoint::from_corner_clockwise(edge),
                    ))
                } else if let Some(edge) = CLOCKWISE.corner_to_edge(c0)
                    && Some(edge) == COUNTER_CLOCKWISE.corner_to_edge(c1)
                {
                    Some((
                        EdgeBoundaryPoint::from_corner_clockwise(edge),
                        EdgeBoundaryPoint::from_corner_counter_clockwise(edge),
                    ))
                } else {
                    None
                }
            }
        };
        match edge_points {
            None => Either::Left(std::iter::once(PathDirective::Linear(
                self.resolve_point(p1),
            ))),
            Some((ebw0, ebw1)) => Either::Right({
                debug_assert_eq!(ebw0.edge, ebw1.edge);
                self.edge_curve.resolve_segment(
                    &self.to_edge[ebw0.edge],
                    EdgeCurveResolveSegment {
                        b0: ebw0.boundary,
                        b1: ebw1.boundary,
                    },
                )
            }),
        }
    }
}

pub struct PixelTransform<'a> {
    sin: f64,
    cos: f64,
    scale: PixelScale,
    dxform: DirectiveTransform<'a>,
    directive_to_pixel: Transform2D<f64, Directive, Pixel>,
}

impl<'a> PixelTransform<'a> {
    pub fn new(theta: f64, scale: f64, edge_curve: &'a EdgeCurve<'a>) -> Self {
        let cos = f64::cos(theta);
        let sin = f64::sin(theta);
        let dxform = DirectiveTransform::new(theta, edge_curve);
        let directive_to_pixel = Transform2D::identity()
            .then_scale(1.0, -1.0)
            .then_translate(Vector2D::new(0.0, sin))
            .then_scale(scale, scale);
        let scale = Scale::new(scale);
        Self {
            sin,
            cos,
            scale,
            dxform,
            directive_to_pixel,
        }
    }

    fn transform_directive(&self, point: DirectivePoint) -> Point2D<f64, Pixel> {
        self.directive_to_pixel.transform_point(point)
    }

    fn transform_directive_vector(&self, vector: Vector2D<f64, Directive>) -> Vector2D<f64, Pixel> {
        self.directive_to_pixel.transform_vector(vector)
    }

    pub const fn sin(&self) -> f64 {
        self.sin
    }

    pub const fn cos(&self) -> f64 {
        self.cos
    }
}

#[derive(Debug, Clone, Copy)]
pub enum UnitSquarePoint {
    Raw(RawUnitSquarePoint),
    Edge(Edge, Boundary),
    Corner(Corner),
}

static UNIT_SQUARE_CORNERS: LazyLock<EnumMap<Corner, RawUnitSquarePoint>> = LazyLock::new(|| {
    enum_map! {
        Corner::Clock1 => RawUnitSquarePoint::new(0.0, 1.0),
        Corner::Clock5 => RawUnitSquarePoint::new(1.0, 1.0),
        Corner::Clock7 => RawUnitSquarePoint::new(1.0, 0.0),
        Corner::Clock11 => RawUnitSquarePoint::new(0.0, 0.0),
    }
});

impl UnitSquarePoint {
    pub fn within_unit_square(self) -> bool {
        match self {
            Self::Raw(raw) => raw.x >= 0.0 && raw.x <= 1.0 && raw.y >= 0.0 && raw.y <= 1.0,
            Self::Edge(_, _) | Self::Corner(_) => true,
        }
    }

    pub fn resolve(self) -> RawUnitSquarePoint {
        match self {
            Self::Raw(raw) => raw,
            Self::Edge(edge, boundary) => {
                let low = UNIT_SQUARE_CORNERS[COUNTER_CLOCKWISE.edge_to_corner(edge)];
                let high = UNIT_SQUARE_CORNERS[CLOCKWISE.edge_to_corner(edge)];
                low + (high - low) * edge::linear_boundary_position(boundary)
            }
            Self::Corner(corner) => UNIT_SQUARE_CORNERS[corner],
        }
    }
}

impl PartialEq for UnitSquarePoint {
    fn eq(&self, other: &Self) -> bool {
        self.resolve() == other.resolve()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct RawSegment<U>(Point2D<f64, U>, Point2D<f64, U>);

impl<U> RawSegment<U> {
    fn crosses(&self, other: &Self) -> Option<Point2D<f64, U>> {
        // https://en.wikipedia.org/wiki/Line%E2%80%93line_intersection#Given_two_points_on_each_line_segment
        let v1 = self.0;
        let v2 = self.1;
        let v3 = other.0;
        let v4 = other.1;
        let diff1 = v2 - v1;
        let diff2 = v4 - v3;
        let det = diff1.x * diff2.y - diff1.y * diff2.x;
        if det == 0.0 {
            return None;
        }
        let t = ((v3.x - v1.x) * diff2.y - (v3.y - v1.y) * diff2.x) / det;
        let u = ((v3.x - v1.x) * diff1.y - (v3.y - v1.y) * diff1.x) / det;
        const ZERO: f64 = 0.000001;
        const ONE: f64 = 0.999999;
        (t > ZERO && t < ONE && u > ZERO && u < ONE).then_some(v1 + (v2 - v1) * t)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Segment(pub UnitSquarePoint, pub UnitSquarePoint);

impl Segment {
    fn to_raw(self) -> RawSegment<UnitSquare> {
        RawSegment(self.0.resolve(), self.1.resolve())
    }

    pub fn crosses(&self, other: &Self) -> Option<RawUnitSquarePoint> {
        self.to_raw().crosses(&other.to_raw())
    }
}

pub fn shoelace_area(it: impl Iterator<Item = Segment>) -> f64 {
    // https://en.wikipedia.org/wiki/Shoelace_formula#Trapezoid_formula
    it.map(|Segment(v1, v2)| {
        let p1 = v1.resolve();
        let p2 = v2.resolve();
        (p1.x * p2.y) - (p1.y * p2.x)
    })
    .sum::<f64>()
        / 2.0
}

#[derive(Clone)]
pub struct PathDirectiveCubic<U> {
    pub c0: Point2D<f64, U>,
    pub c1: Point2D<f64, U>,
    pub p1: Point2D<f64, U>,
}

pub enum PathDirective<U> {
    Start(Point2D<f64, U>),
    Linear(Point2D<f64, U>),
    Cubic(PathDirectiveCubic<U>),
    End,
}

impl<U> PathDirective<U> {
    fn transform<D>(&self, xform: &Transform2D<f64, U, D>) -> PathDirective<D> {
        match self {
            Self::Start(p0) => PathDirective::Start(xform.transform_point(*p0)),
            Self::Linear(p1) => PathDirective::Linear(xform.transform_point(*p1)),
            Self::Cubic(PathDirectiveCubic { c0, c1, p1 }) => {
                PathDirective::Cubic(PathDirectiveCubic {
                    c0: xform.transform_point(*c0),
                    c1: xform.transform_point(*c1),
                    p1: xform.transform_point(*p1),
                })
            }
            Self::End => PathDirective::End,
        }
    }
}

struct PathWriter<'a, W> {
    xform: &'a PixelTransform<'a>,
    w: W,
}

impl<'a, W: Write> PathWriter<'a, W> {
    const fn new(xform: &'a PixelTransform, w: W) -> Self {
        Self { xform, w }
    }

    fn point(&mut self, point: DirectivePoint) -> std::fmt::Result {
        let point = self.xform.transform_directive(point);
        write!(self.w, " {} {}", point.x, point.y)
    }

    fn directive(&mut self, directive: &PathDirective<Directive>) -> std::fmt::Result {
        match directive {
            PathDirective::Start(p0) => {
                write!(self.w, "M")?;
                self.point(*p0)?;
            }
            PathDirective::Linear(p1) => {
                write!(self.w, " L")?;
                self.point(*p1)?;
            }
            PathDirective::Cubic(PathDirectiveCubic { c0, c1, p1 }) => {
                write!(self.w, " C")?;
                self.point(*c0)?;
                self.point(*c1)?;
                self.point(*p1)?;
            }
            PathDirective::End => write!(self.w, " Z")?,
        }
        Ok(())
    }
}

fn poly_path(
    poly: &Poly,
    xform: &DirectiveTransform,
) -> impl Iterator<Item = PathDirective<Directive>> {
    poly.iter()
        .next()
        .map(|segment| PathDirective::Start(xform.resolve_point(segment.0)))
        .into_iter()
        .chain(
            poly.iter()
                .flat_map(|segment| xform.resolve_segment(*segment)),
        )
        .chain(std::iter::once(PathDirective::End))
}

pub struct PolyLands(pub BTreeMap<LandNum, Poly>);

#[derive(Debug, thiserror::Error)]
#[error("PolyIntersectsItselfOnEdge")]
pub struct PolyIntersectsItselfOnEdge;

fn check_poly_edge_intersection(
    poly_path: &[PathDirective<Directive>],
) -> Result<(), PolyIntersectsItselfOnEdge> {
    let mut cubics = Vec::new();
    let mut linears = Vec::new();
    let mut p0 = DirectivePoint::zero();
    for directive in poly_path {
        match directive {
            PathDirective::Start(new_p0) => {
                assert!(p0.x == 0.0);
                assert!(p0.y == 0.0);
                p0 = *new_p0;
            }
            PathDirective::End => (),
            PathDirective::Linear(p1) => {
                linears.push(RawSegment(p0, *p1));
                p0 = *p1;
            }
            PathDirective::Cubic(PathDirectiveCubic { c0, c1, p1 }) => {
                cubics.push(CubicCurveSamples::new(CubicCurve {
                    p0,
                    directive: PathDirectiveCubic {
                        c0: *c0,
                        c1: *c1,
                        p1: *p1,
                    },
                }));
                p0 = *p1;
            }
        }
    }
    for linear in &linears {
        // A true cut through the edge must hit twice: once to get "over" the edge, then again to go
        // back "under" it. A single hit can come from a close call that only hit the linear
        // approximation of a sample.
        let mut already_hit = false;
        for cubic in &cubics {
            if cubic.intersects(linear).is_some() {
                if already_hit {
                    return Err(PolyIntersectsItselfOnEdge);
                }
                already_hit = true;
            }
        }
    }
    Ok(())
}

fn emit_setup_symbols(
    out: &mut impl Write,
    setup: &[SetupSymbol],
    poly: &Poly,
    xform: &PixelTransform<'_>,
) -> std::fmt::Result {
    let (seg, p0, p1) = poly
        .iter()
        .map(|seg| {
            (
                seg,
                xform.dxform.resolve_point(seg.0),
                xform.dxform.resolve_point(seg.1),
            )
        })
        .min_by(|(_, a_p0, a_p1), (_, b_p0, b_p1)| (a_p0.y + a_p1.y).total_cmp(&(b_p0.y + b_p1.y)))
        .expect("Poly path must have at least one segment");
    let (seg, p0) = if p0.x < p1.x {
        (*seg, p0)
    } else {
        (Segment(seg.1, seg.0), p1)
    };
    let p1 = match xform
        .dxform
        .resolve_segment(seg)
        .next()
        .expect("Resolved segment must have at least one directive")
    {
        PathDirective::Start(_) | PathDirective::End => {
            panic!("Expected only midpoints in resolved segment")
        }
        PathDirective::Linear(p1) => p1,
        PathDirective::Cubic(PathDirectiveCubic { c0, c1: _, p1: _ }) => c0,
    };

    let diff = p1 - p0;
    let direction = diff.normalize();
    let rotate_in = Vector2D::<f64, Directive>::new(-direction.y, direction.x);

    let rotate_degrees = -direction.angle_from_x_axis().to_degrees();
    let dim = (assets::SETUP_SYMBOL_SCALE * xform.scale).get();
    let mut cursor = xform.transform_directive(p0)
        + xform.transform_directive_vector(direction / 40.0)
        + xform.transform_directive_vector(rotate_in / 50.0)
        - Vector2D::new(0.0, dim);
    let step = xform.transform_directive_vector(direction * assets::SETUP_SYMBOL_SCALE.get());
    for symbol in setup {
        let url = assets::setup_symbol_url(*symbol);
        let Point2D { x, y, .. } = cursor;
        let Point2D { x: cx, y: cy, .. } = cursor + Vector2D::new(dim / 2.0, dim / 2.0);
        writeln!(
            out,
            r##"<use href="#{url}" x="{x}" y="{y}" transform="rotate({rotate_degrees} {cx} {cy})"/>"##
        )?;
        // cursor += direction.cast_unit() * dim;
        cursor += step;
    }
    Ok(())
}

#[derive(Debug, thiserror::Error)]
pub enum EmitSvgError {
    #[error("Fmt({0})")]
    Fmt(#[from] std::fmt::Error),
    #[error("{0}")]
    PolyIntersectsItselfOnEdge(#[from] PolyIntersectsItselfOnEdge),
}

pub fn emit(
    out: &mut impl Write,
    layout: &Layout,
    lands: PolyLands,
    xform: &PixelTransform,
) -> Result<(), EmitSvgError> {
    // TODO dig deeper to why `.highest()` cuts it a bit short.
    //      ideally `.highest()` would be fixed and `* 1.1` would not be needed here.
    let high = xform.dxform.edge_curve.highest() * 1.1;
    let viewbox0 = xform
        .dxform
        .resolve_point(UnitSquarePoint::Raw(RawUnitSquarePoint::new(
            -high.get(),
            -high.get(),
        )))
        * xform.scale;
    let viewbox1 = xform
        .dxform
        .resolve_point(UnitSquarePoint::Raw(RawUnitSquarePoint::new(
            1.0 + 2.0 * high.get(),
            1.0 + 2.0 * high.get(),
        )))
        * xform.scale;
    writeln!(
        out,
        r#"<svg xmlns="http://www.w3.org/2000/svg"
         viewBox="{} {} {} {}"
         width="{}"
         height="{}"
         overflow="visible">"#,
        viewbox0.x,
        viewbox0.y,
        viewbox1.x,
        viewbox1.y,
        viewbox1.x - viewbox0.x,
        viewbox1.y - viewbox0.y,
    )?;

    writeln!(out, r"<defs>")?;
    assets::write_defs(out, xform.scale)?;
    writeln!(out, "</defs>")?;

    writeln!(out, r#"<g clip-path="url(#board)"/><g>"#)?;

    for (land, poly) in lands.0.iter() {
        let terrain = layout.terrains[land];
        let url = assets::terrain_url(terrain);
        let mut path = String::new();
        let mut writer = PathWriter::new(xform, &mut path);
        let poly_path = poly_path(poly, &xform.dxform).collect::<Vec<_>>();
        check_poly_edge_intersection(&poly_path)?;
        for directive in poly_path {
            writer.directive(&directive)?;
        }
        writeln!(
            out,
            r#"<path d="{path}" fill="url(#{url})" stroke="black" stroke-width="1" />"#
        )?;
    }

    for (land, poly) in lands.0.iter() {
        let setup = &layout.setup[land];
        emit_setup_symbols(out, setup, poly, xform)?;
    }

    writeln!(out, "</g>")?;
    writeln!(out, "</svg>")?;

    Ok(())
}
