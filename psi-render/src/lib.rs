use std::{collections::BTreeMap, fmt::Write as _, ops::Deref, sync::LazyLock};

use enum_map::{EnumMap, enum_map};
use euclid::{Point2D, Scale, Transform2D, Vector2D};
use psi_topology::layout::{Boundary, Corner, LandNum, Layout, Terrain};

mod for_seg_vor;
mod force_only;
mod poly;
mod texture;
mod units;

use poly::{Poly, PolyBuilder};
use texture::LandTextureBlobs;
use units::{Pixel, Pure, UnitSquare};

pub use texture::PsiRenderTextureConfig;
pub use units::UnitSquarePoint;

fn boundary_position(boundary: Boundary) -> Scale<f64, Pure, UnitSquare> {
    const _: () = assert!(Boundary::MIN == 1);
    Scale::new((boundary.0 as f64 - 0.2) / (Boundary::MAX + 1) as f64)
}

#[derive(Debug, Clone, Copy)]
struct NormalizedVec2(Vector2D<f64, Pure>);

impl NormalizedVec2 {
    const fn const_new(x: f64, y: f64) -> Option<Self> {
        if (x * x + y * y) == 1.0 {
            Some(Self(Vector2D::new(x, y)))
        } else {
            None
        }
    }
}

impl<U> From<Vector2D<f64, U>> for NormalizedVec2 {
    fn from(v: Vector2D<f64, U>) -> Self {
        Self(v * Scale::new(1.0 / v.length()))
    }
}

impl Deref for NormalizedVec2 {
    type Target = Vector2D<f64, Pure>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

fn within_unit_square(point: UnitSquarePoint) -> bool {
    point.x >= 0.0 && point.x <= 1.0 && point.y >= 0.0 && point.y <= 1.0
}

static UNIT_SQUARE_CORNERS: LazyLock<EnumMap<Corner, UnitSquarePoint>> = LazyLock::new(|| {
    enum_map! {
        Corner::Clock1 => UnitSquarePoint::new(0.0, 1.0),
        Corner::Clock5 => UnitSquarePoint::new(1.0, 1.0),
        Corner::Clock7 => UnitSquarePoint::new(1.0, 0.0),
        Corner::Clock11 => UnitSquarePoint::new(0.0, 0.0),
    }
});

type PixelScale = Scale<f64, UnitSquare, Pixel>;

struct PixelTransform {
    cos: f64,
    scale: PixelScale,
    tilt: Transform2D<f64, UnitSquare, UnitSquare>,
    point_to_pixel: Transform2D<f64, UnitSquare, Pixel>,
}

impl PixelTransform {
    fn new(theta: f64, scale: f64) -> Self {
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

    fn transform_point(&self, point: UnitSquarePoint) -> Point2D<f64, Pixel> {
        self.point_to_pixel.transform_point(point)
    }
}

fn ocean(xform: &PixelTransform) -> Poly {
    let mut poly = PolyBuilder::default();
    poly.push(UNIT_SQUARE_CORNERS[Corner::Clock1]);
    poly.push(UNIT_SQUARE_CORNERS[Corner::Clock11]);
    poly.push(UnitSquarePoint::new(-xform.cos, 0.5));
    poly.poly()
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Segment(pub UnitSquarePoint, pub UnitSquarePoint);

impl Segment {
    pub fn crosses(&self, other: &Self) -> Option<UnitSquarePoint> {
        // https://en.wikipedia.org/wiki/Line%E2%80%93line_intersection#Given_two_points_on_each_line_segment
        let (v1, v2) = (self.0, self.1);
        let (v3, v4) = (other.0, other.1);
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

fn poly_path(poly: &Poly, xform: &PixelTransform) -> Result<String, std::fmt::Error> {
    let mut path = String::new();
    for (i, segment) in poly.iter().enumerate() {
        let directive = if i == 0 { 'M' } else { 'L' };
        let Segment(v0, v1) = segment;
        let Point2D { x: x0, y: y0, .. } = xform.transform_point(*v0);
        let Point2D { x: x1, y: y1, .. } = xform.transform_point(*v1);
        write!(&mut path, "{directive} {x0} {y0} {x1} {y1} ")?
    }
    write!(&mut path, "Z")?;
    Ok(path)
}

struct PolyLands(BTreeMap<LandNum, (Terrain, Poly)>);

fn emit(
    lands: PolyLands,
    xform: &PixelTransform,
    textures: &LandTextureBlobs<'_>,
) -> Result<String, std::fmt::Error> {
    let mut out = String::new();
    let viewbox = xform.tilt.transform_point(UnitSquarePoint::new(1.0, 1.0)) * xform.scale;
    writeln!(
        &mut out,
        r#"<svg xmlns="http://www.w3.org/2000/svg"
         viewBox="0 0 {0} {1}"
         width="{0}"
         height="{1}">"#,
        viewbox.x, viewbox.y,
    )?;

    writeln!(
        &mut out,
        r#"<defs>\n  <clipPath id="board"><rect x="0" y="0" width="{}" height="{}" /></clipPath>\n"#,
        viewbox.x, viewbox.y,
    )?;
    textures.write_defs(&mut out, xform.scale)?;
    writeln!(&mut out, "</defs>")?;

    writeln!(&mut out, r#"<g clip-path="url(#board)">"#)?;

    for (terrain, poly) in lands.0.values() {
        let fill = texture::fill(*terrain);

        let path = poly_path(poly, xform)?;
        writeln!(
            &mut out,
            r#"<path d="{path}" fill="{fill}" stroke="black" stroke-width="1" />"#
        )?;
    }

    writeln!(&mut out, "</g>")?;
    writeln!(&mut out, "</svg>")?;

    Ok(out)
}

#[derive(Debug, thiserror::Error)]
pub enum PsiRenderError {
    #[error("ForSegVor({0})")]
    ForSegVor(#[from] for_seg_vor::ForSegVorError),
    #[error("ForceOnly({0})")]
    ForceOnly(#[from] force_only::ForceOnlyError),
    #[error("Fmt({0})")]
    Fmt(#[from] std::fmt::Error),
}

pub enum PsiRenderAlgo {
    ForSegVor,
    ForceOnly(force_only::ForceOnlyConfig),
}

impl Default for PsiRenderAlgo {
    fn default() -> Self {
        Self::ForceOnly(Default::default())
    }
}

pub fn from_layout(
    layout: &Layout,
    scale: f64,
    theta: f64,
    algo: &PsiRenderAlgo,
    textures: PsiRenderTextureConfig<'_>,
) -> Result<String, PsiRenderError> {
    let xform = PixelTransform::new(theta, scale);
    let mut poly_lands = match algo {
        PsiRenderAlgo::ForSegVor => for_seg_vor::for_seg_vor(layout)?,
        PsiRenderAlgo::ForceOnly(config) => force_only::force_only(layout, config)?,
    };
    poly_lands
        .0
        .insert(LandNum(0), (Terrain::Ocean, ocean(&xform)));
    let svg = emit(poly_lands, &xform, &textures.blobs())?;
    Ok(svg)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    fn force_only() -> PsiRenderAlgo {
        let default = force_only::ForceOnlyConfig::default();
        PsiRenderAlgo::ForceOnly(force_only::ForceOnlyConfig {
            spring_force: default.spring_force * Scale::new(10.0),
            pressure: default.pressure * Scale::new(10.0),
            spring_force2: default.spring_force2 * Scale::new(10.0),
            edge_push_force: default.edge_push_force * Scale::new(10.0),
            spring_iters: default.spring_iters / 10,
            deflate_iters: default.deflate_iters / 10,
        })
    }

    #[rstest::rstest]
    fn consistent_output(#[values(PsiRenderAlgo::ForSegVor, force_only())] algo: PsiRenderAlgo) {
        const SCALE: f64 = 1000.0;
        const THETA: f64 = std::f64::consts::FRAC_PI_2;
        let mut outputs = HashSet::new();
        for layout in [
            psi_topology::layout::data::A.layout(),
            psi_topology::layout::data::B.layout(),
            psi_topology::layout::data::C.layout(),
            psi_topology::layout::data::D.layout(),
            psi_topology::layout::data::E.layout(),
            psi_topology::layout::data::F.layout(),
            psi_topology::layout::data::G.layout(),
            psi_topology::layout::data::H.layout(),
        ] {
            let factory = || {
                from_layout(
                    &layout,
                    SCALE,
                    THETA,
                    &algo,
                    PsiRenderTextureConfig::default(),
                )
                .unwrap()
            };
            let svg = factory();
            assert!(outputs.insert(svg.clone()));
            for _ in 0..2 {
                let svg2 = factory();
                assert_eq!(svg, svg2);
            }
        }
    }
}
