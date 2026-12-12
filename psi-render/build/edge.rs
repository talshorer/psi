use std::{collections::HashMap, error::Error, path::Path};

use euclid::{Scale, Transform2D, Vector2D};
use psi_svg::{
    PathDirectiveCubic,
    edge::linear_boundary_position,
    units::{Pixel, RawUnitSquarePoint, UnitSquare},
};
use psi_topology::layout::Boundary;
use quote::quote;

type PixelVector = Vector2D<f64, Pixel>;

trait PathBuilder {
    fn c(&mut self, c0: PixelVector, c1: PixelVector, p1: PixelVector);
    fn s(&mut self, c1: PixelVector, p1: PixelVector);
}

#[derive(Default)]
struct Endpoint(PixelVector);

impl PathBuilder for Endpoint {
    fn c(&mut self, _c0: PixelVector, _c1: PixelVector, p1: PixelVector) {
        self.0 += p1;
    }

    fn s(&mut self, _c1: PixelVector, p1: PixelVector) {
        self.0 += p1;
    }
}

struct DirectiveBuilder {
    cursor: RawUnitSquarePoint,
    last_control: RawUnitSquarePoint,
    xform: Transform2D<f64, Pixel, UnitSquare>,
    directives: Vec<PathDirectiveCubic<UnitSquare>>,
}

impl DirectiveBuilder {
    fn new(scale: Scale<f64, Pixel, UnitSquare>) -> Self {
        Self {
            cursor: RawUnitSquarePoint::zero(),
            last_control: RawUnitSquarePoint::zero(),
            xform: Transform2D::<_, _, UnitSquare>::scale(scale.get(), -scale.get()),
            directives: Vec::new(),
        }
    }

    fn push(&mut self, new: PathDirectiveCubic<UnitSquare>) {
        self.last_control = new.c1;
        self.cursor = new.p1;
        self.directives.push(new);
    }

    fn reflect(&mut self) {
        for i in (0..self.directives.len()).rev() {
            let PathDirectiveCubic { c0, c1, p1 } = self.directives[i].clone();
            let p0 = i
                .checked_sub(1)
                .map(|i| self.directives[i].p1)
                .unwrap_or_default();
            self.push(PathDirectiveCubic {
                c0: self.cursor - (c1 - p1),
                c1: self.cursor - (c0 - p1),
                p1: self.cursor - (p0 - p1),
            });
        }
    }
}

impl PathBuilder for DirectiveBuilder {
    fn c(&mut self, c0: PixelVector, c1: PixelVector, p1: PixelVector) {
        self.push(PathDirectiveCubic {
            c0: self.cursor + self.xform.transform_vector(c0),
            c1: self.cursor + self.xform.transform_vector(c1),
            p1: self.cursor + self.xform.transform_vector(p1),
        });
    }

    fn s(&mut self, c1: PixelVector, p1: PixelVector) {
        self.push(PathDirectiveCubic {
            c0: self.last_control + (self.cursor - self.last_control) * 2.0,
            c1: self.cursor + self.xform.transform_vector(c1),
            p1: self.cursor + self.xform.transform_vector(p1),
        });
    }
}

fn run_path_builder<P: PathBuilder>(mut pb: P) -> P {
    const fn pixvec(x: i64, y: i64) -> PixelVector {
        PixelVector::new(x as f64, y as f64)
    }
    macro_rules! path {
            (@munch) => {};
            (@munch c
                $c0x:literal $c0y:literal,
                $c1x:literal $c1y:literal,
                $p1x:literal $p1y:literal
                $($tail:tt)*
            ) => {
                pb.c(pixvec($c0x, $c0y), pixvec($c1x, $c1y), pixvec($p1x, $p1y));
                path!(@munch $($tail)*)
            };
            (@munch s
                $c1x:literal $c1y:literal,
                $p1x:literal $p1y:literal
                $($tail:tt)*
            ) => {
                pb.s(pixvec($c1x, $c1y), pixvec($p1x, $p1y));
                path!(@munch $($tail)*)
            };
            { M $mx:literal $my:literal $($tail:tt)* } => { path!(@munch $($tail)+) };
        }
    path! {
        M 100 300
        c 25 0, 42 -7, 65 -15
        s 60 -5, 60 15
        s 25 35, 50 40
        s 75 10, 87 -15
        s 32 -25, 37 -25
        s 7 0, 10 0
    };
    pb
}

struct SingleCubicCurveLerp {
    q0: RawUnitSquarePoint,
    q2: RawUnitSquarePoint,
    r0: RawUnitSquarePoint,
    r1: RawUnitSquarePoint,
    m: RawUnitSquarePoint,
}

struct SingleCubicCurve {
    p0: RawUnitSquarePoint,
    directive: PathDirectiveCubic<UnitSquare>,
}

impl SingleCubicCurve {
    fn lerp(&self, t: f64) -> SingleCubicCurveLerp {
        debug_assert_eq!(t.clamp(0.0, 1.0), t);
        // https://en.wikipedia.org/wiki/B%C3%A9zier_curve#Higher-order_curves
        let q0 = self.p0.lerp(self.directive.c0, t);
        let q1 = self.directive.c0.lerp(self.directive.c1, t);
        let q2 = self.directive.c1.lerp(self.directive.p1, t);
        let r0 = q0.lerp(q1, t);
        let r1 = q1.lerp(q2, t);
        let m = r0.lerp(r1, t);
        SingleCubicCurveLerp { q0, q2, r0, r1, m }
    }
}

struct SingleCubicCurveSample {
    t: f64,
    length_up_to: f64,
}

struct SingleCubicCurveSamples {
    curve: SingleCubicCurve,
    total_length: f64,
    samples: Vec<SingleCubicCurveSample>,
}

impl SingleCubicCurveSamples {
    const STEPS: usize = 1000;

    fn new(curve: SingleCubicCurve) -> Self {
        let mut samples = Vec::new();
        let mut total_length = 0.0;
        let mut cursor = curve.p0;
        for step in 0..Self::STEPS {
            let t = step as f64 / Self::STEPS as f64;
            let new = curve.lerp(t).m;
            total_length += new.distance_to(cursor);
            cursor = new;
            samples.push(SingleCubicCurveSample {
                t,
                length_up_to: total_length,
            });
        }
        Self {
            curve,
            total_length,
            samples,
        }
    }

    fn curve_to_lerp(&self, length_along: f64) -> SingleCubicCurveLerp {
        let idx = match self
            .samples
            .binary_search_by(|sample| sample.length_up_to.total_cmp(&length_along))
        {
            Ok(idx) => idx,
            Err(idx) => idx - 1,
        };
        let sample = &self.samples[idx];
        debug_assert!(length_along >= sample.length_up_to);
        debug_assert!(
            self.samples
                .get(idx + 1)
                .is_none_or(|next_sample| length_along < next_sample.length_up_to)
        );
        self.curve.lerp(sample.t)
    }
}

struct CubicCurveSamples {
    total_length: f64,
    parts: Vec<SingleCubicCurveSamples>,
}

impl CubicCurveSamples {
    fn calc_total_length(parts: &[SingleCubicCurveSamples]) -> f64 {
        parts.iter().map(|part| part.total_length).sum()
    }

    fn new(directives: &[PathDirectiveCubic<UnitSquare>]) -> Self {
        let mut parts = Vec::<SingleCubicCurveSamples>::with_capacity(directives.len());
        for directive in directives.iter().cloned() {
            parts.push(SingleCubicCurveSamples::new(SingleCubicCurve {
                p0: parts
                    .last()
                    .map(|part| part.curve.directive.p1)
                    .unwrap_or_default(),
                directive,
            }));
        }
        let total_length = Self::calc_total_length(&parts);
        Self {
            total_length,
            parts,
        }
    }

    fn cut(&mut self, t: f64) -> usize {
        debug_assert_eq!(t.clamp(0.0, 1.0), t);
        let mut left = self.total_length * t;
        let (idx, part) = self
            .parts
            .iter()
            .enumerate()
            .find(|(_, part)| {
                if left < part.total_length {
                    true
                } else {
                    left -= part.total_length;
                    false
                }
            })
            .unwrap_or_else(|| {
                let part = &self.parts.last().unwrap();
                left = part.total_length;
                (self.parts.len() - 1, part)
            });
        let SingleCubicCurveLerp { q0, q2, r0, r1, m } = part.curve_to_lerp(left);
        let p0 = part.curve.p0;
        let p1 = part.curve.directive.p1;
        self.parts[idx] = SingleCubicCurveSamples::new(SingleCubicCurve {
            p0,
            directive: PathDirectiveCubic {
                c0: q0,
                c1: r0,
                p1: m,
            },
        });
        self.parts.insert(
            idx + 1,
            SingleCubicCurveSamples::new(SingleCubicCurve {
                p0: m,
                directive: PathDirectiveCubic { c0: r1, c1: q2, p1 },
            }),
        );
        self.total_length = Self::calc_total_length(&self.parts);
        idx + 1
    }

    fn split_off(&mut self, at: usize) -> Vec<PathDirectiveCubic<UnitSquare>> {
        self.parts
            .split_off(at)
            .into_iter()
            .map(|part| part.curve.directive)
            .collect()
    }
}

fn syntax_tree(curves: Vec<Vec<PathDirectiveCubic<UnitSquare>>>) -> proc_macro2::TokenStream {
    let curves = curves.into_iter().map(|curve| {
        let directives = curve.into_iter().map(|PathDirectiveCubic { c0, c1, p1 }| {
            let round = |v| format!("{v:.6}").parse::<f64>().unwrap();
            let c0x = round(c0.x);
            let c0y = round(c0.y);
            let c1x = round(c1.x);
            let c1y = round(c1.y);
            let p1x = round(p1.x);
            let p1y = round(p1.y);
            quote! {
                PathDirective::Cubic(PathDirectiveCubic {
                    c0: RawUnitSquarePoint::new(#c0x, #c0y),
                    c1: RawUnitSquarePoint::new(#c1x, #c1y),
                    p1: RawUnitSquarePoint::new(#p1x, #p1y)
                })
            }
        });
        quote! { &[#(#directives,)*] }
    });
    quote! {
        use psi_svg::{
            PathDirective, PathDirectiveCubic,
            edge::EdgeCurve,
            units::RawUnitSquarePoint,
        };

        pub(crate) const EDGE_CURVE_CUBIC: EdgeCurve = EdgeCurve::new([
            #(#curves,)*
        ]);
    }
}

/// Start with an SVG that looks close to half a board's edge (`run_path_builder`)`, then:
/// - Transform from 60-degree-tilt pixel space to unit square space.
/// - Convert it to absolute points and convert smooth (`d`) to raw cubic (`C`).
/// - Add a reflection of itself.
/// - Split by relative length at every boundary position, cut path.
pub(super) fn generate_edge_curve(out_dir: &Path) -> Result<(), Box<dyn Error>> {
    let scale = run_path_builder(Endpoint::default()).0.length() * 2.0;

    let mut directive_builder =
        run_path_builder(DirectiveBuilder::new(Scale::new(scale).inverse()));
    directive_builder.reflect();
    assert!((directive_builder.cursor - RawUnitSquarePoint::new(1.0, 0.0)).length() < 1e-6);
    let directives = directive_builder.directives;

    let mut samples = CubicCurveSamples::new(&directives);
    let indices = Boundary::iter()
        .map(|boundary| (boundary, samples.cut(linear_boundary_position(boundary))))
        .collect::<HashMap<_, _>>();
    let mut curves = Boundary::iter()
        .rev()
        .map(|boundary| samples.split_off(indices[&boundary]))
        .collect::<Vec<_>>();
    curves.push(samples.split_off(0));
    curves.reverse();

    let syntax_tree = syntax_tree(curves);
    let payload = prettyplease::unparse(&syn::parse2(syntax_tree)?);
    std::fs::write(out_dir.join("edge_curve.rs"), payload)?;

    Ok(())
}
