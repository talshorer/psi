use std::{collections::BTreeMap, fmt::Write, sync::LazyLock};

use enum_map::{EnumMap, enum_map};
use euclid::{Point2D, Scale, Transform2D, Vector2D};
use psi_topology::layout::{
    Boundary, CLOCKWISE, COUNTER_CLOCKWISE, Corner, Edge, LandNum, Terrain,
};

use crate::{
    poly::Poly,
    texture::LandTextureBlobs,
    units::{Pixel, RawUnitSquarePoint, UnitSquare},
};

pub mod poly;
pub mod texture;
pub mod units;

pub fn boundary_position(boundary: Boundary) -> f64 {
    const _: () = assert!(Boundary::MIN.0 == 1);
    (boundary.0 as f64 - 0.2) / (Boundary::MAX.0 + 1) as f64
}

type PixelScale = Scale<f64, UnitSquare, Pixel>;

pub struct PixelTransform {
    cos: f64,
    scale: PixelScale,
    tilt: Transform2D<f64, UnitSquare, UnitSquare>,
    point_to_pixel: Transform2D<f64, UnitSquare, Pixel>,
}

impl PixelTransform {
    pub fn new(theta: f64, scale: f64) -> Self {
        let cos = f64::cos(theta);
        let sin = f64::sin(theta);
        let tilt = Transform2D::new(1.0, 0.0, cos, sin, 0.0, 0.0);
        let point_to_pixel = tilt
            .then_scale(1.0, -1.0)
            .then_translate(Vector2D::new(0.0, sin))
            .then_scale(scale, scale)
            .with_destination::<Pixel>();
        let scale = Scale::new(scale);
        Self {
            cos,
            scale,
            tilt,
            point_to_pixel,
        }
    }

    fn transform_point(&self, point: RawUnitSquarePoint) -> Point2D<f64, Pixel> {
        self.point_to_pixel.transform_point(point)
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
                low + (high - low) * boundary_position(boundary)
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

enum PathDirective {
    Start(RawUnitSquarePoint),
    Linear(RawUnitSquarePoint),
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

    fn point(&mut self, point: RawUnitSquarePoint) -> std::fmt::Result {
        let point = self.xform.transform_point(point);
        write!(self.w, " {} {}", point.x, point.y)
    }

    fn directive(&mut self, directive: PathDirective) -> std::fmt::Result {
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

fn poly_path(poly: &Poly) -> impl Iterator<Item = PathDirective> {
    poly.iter()
        .next()
        .map(|segment| PathDirective::Start(segment.0.resolve()))
        .into_iter()
        .chain(
            poly.iter()
                .map(|segment| PathDirective::Linear(segment.1.resolve())),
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
        .tilt
        .transform_point(RawUnitSquarePoint::new(1.0, 1.0))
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
        for directive in poly_path(poly) {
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
