use std::{collections::BTreeMap, fmt::Write, sync::LazyLock};

use enum_map::{EnumMap, enum_map};
use euclid::{Point2D, Scale, Transform2D, Vector2D};
use psi_topology::layout::{
    Boundary, CLOCKWISE, COUNTER_CLOCKWISE, Corner, Edge, LandNum, Terrain,
};

use crate::{
    poly::Poly,
    texture::LandTextureBlobs,
    units::{Directive, DirectivePoint, Pixel, RawUnitSquarePoint, UnitSquare},
};

pub mod edge;
pub mod poly;
pub mod texture;
pub mod units;

type PixelScale = Scale<f64, Directive, Pixel>;

struct DirectiveTransform {
    tilt: Transform2D<f64, UnitSquare, Directive>,
}

impl DirectiveTransform {
    fn new(theta: f64) -> Self {
        let (sin, cos) = theta.sin_cos();
        let tilt = Transform2D::new(1.0, 0.0, cos, sin, 0.0, 0.0);
        Self { tilt }
    }

    fn resolve_point(&self, point: UnitSquarePoint) -> Point2D<f64, Directive> {
        self.tilt.transform_point(point.resolve())
    }
}

pub struct PixelTransform {
    sin: f64,
    cos: f64,
    scale: PixelScale,
    dxform: DirectiveTransform,
    directive_to_pixel: Transform2D<f64, Directive, Pixel>,
}

impl PixelTransform {
    pub fn new(theta: f64, scale: f64) -> Self {
        let cos = f64::cos(theta);
        let sin = f64::sin(theta);
        let dxform = DirectiveTransform::new(theta);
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
pub struct Segment(pub UnitSquarePoint, pub UnitSquarePoint);

impl Segment {
    pub fn crosses(&self, other: &Self) -> Option<RawUnitSquarePoint> {
        // https://en.wikipedia.org/wiki/Line%E2%80%93line_intersection#Given_two_points_on_each_line_segment
        let v1 = self.0.resolve();
        let v2 = self.1.resolve();
        let v3 = other.0.resolve();
        let v4 = other.1.resolve();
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

enum PathDirective<U> {
    Start(Point2D<f64, U>),
    Linear(Point2D<f64, U>),
    End,
}

struct PathWriter<'a, W> {
    xform: &'a PixelTransform,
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

    fn directive(&mut self, directive: PathDirective<Directive>) -> std::fmt::Result {
        match directive {
            PathDirective::Start(p0) => {
                write!(self.w, "M")?;
                self.point(p0)?;
            }
            PathDirective::Linear(p1) => {
                write!(self.w, " L")?;
                self.point(p1)?;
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
                .map(|segment| PathDirective::Linear(xform.resolve_point(segment.1))),
        )
        .chain(std::iter::once(PathDirective::End))
}

pub struct PolyLands(pub BTreeMap<LandNum, (Terrain, Poly)>);

pub fn emit(
    out: &mut impl Write,
    lands: PolyLands,
    xform: &PixelTransform,
    textures: &LandTextureBlobs<'_>,
) -> std::fmt::Result {
    let viewbox = xform
        .dxform
        .resolve_point(UnitSquarePoint::Raw(RawUnitSquarePoint::new(1.0, 1.0)))
        * xform.scale;
    writeln!(
        out,
        r#"<svg xmlns="http://www.w3.org/2000/svg"
         viewBox="0 0 {0} {1}"
         width="{0}"
         height="{1}">"#,
        viewbox.x, viewbox.y,
    )?;

    writeln!(
        out,
        r#"<defs>\n  <clipPath id="board"><rect x="0" y="0" width="{}" height="{}" /></clipPath>\n"#,
        viewbox.x, viewbox.y,
    )?;
    textures.write_defs(out, xform.scale)?;
    writeln!(out, "</defs>")?;

    writeln!(out, r#"<g clip-path="url(#board)">"#)?;

    for (terrain, poly) in lands.0.values() {
        let fill = texture::fill(*terrain);

        let mut path = String::new();
        let mut writer = PathWriter::new(xform, &mut path);
        for directive in poly_path(poly, &xform.dxform) {
            writer.directive(directive)?;
        }
        writeln!(
            out,
            r#"<path d="{path}" fill="{fill}" stroke="black" stroke-width="1" />"#
        )?;
    }

    writeln!(out, "</g>")?;
    writeln!(out, "</svg>")?;

    Ok(())
}
